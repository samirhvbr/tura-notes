import { useEffect, useRef, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import * as ipc from "../ipc";
import { t } from "../i18n";
import { useWorkspace } from "../stores/workspace";
import { errorText } from "./StatusBar";
import { DeviceList } from "./DeviceList";
import { SignIn } from "./SignIn";

/** Network hints are advisory. Unknown power/connection conservatively pauses
 * unless the owner explicitly permits it. Never infer AC power from no API. */
export async function conditions(): Promise<ipc.SyncConditions> {
  const host = navigator as Navigator & {
    connection?: { saveData?: boolean; effectiveType?: string; type?: string };
    getBattery?: () => Promise<{ charging: boolean }>;
  };
  const network = host.connection;
  let charging: boolean | null = null;
  if (host.getBattery) {
    try { charging = await Promise.race([host.getBattery().then(b => b.charging), new Promise<null>(resolve => setTimeout(() => resolve(null), 1000))]); } catch { /* unknown */ }
  }
  // Wi-Fi does not prove an unmetered connection; only an explicit browser
  // save-data signal proves restriction. Unknown remains unknown.
  return { online: navigator.onLine === true, metered: network?.saveData === true || network?.type === "cellular" ? true : null, charging };
}
const initial: ipc.SyncPairRequest = {state_dir:"",source:"",origin:"",workspace:"",scope:null,token_file:"",allow_private:false,mode:"reconcile"};
/**
 * Where the half-filled pairing form is kept between runs.
 *
 * Every field here was plain component state, so it emptied on unmount — and
 * this is the one form in the application whose own instructions tell you to
 * close the workspace, next to a button that restarts the process. Reported
 * exactly that way: *"o app fechou e abriu e já perdi tudo que tinha digitado"*.
 * Six paths and a server address, typed twice.
 *
 * **No secret goes in here.** The credential *file's path* does, because that
 * is what the form holds; the credential itself is read by the Rust side from
 * that path and never crosses into the frontend at all.
 */
const draftKey = "tura-pair-draft";
function loadDraft(): ipc.SyncPairRequest {
  try {
    const raw = localStorage.getItem(draftKey);
    // Spread over `initial` rather than trusting the stored shape: a draft
    // written by an older build is missing whatever was added since, and a
    // missing field must be empty rather than `undefined` in a value input.
    return raw ? {...initial, ...JSON.parse(raw) as Partial<ipc.SyncPairRequest>} : initial;
  } catch { return initial; }
}
const defaults = {enabled:false,interval_seconds:300,allow_metered:false,allow_battery:false,capture_saved:false,capture_new:false,capture_renames:false};

export function DeviceSync() {
  const workspace = useWorkspace(s => s.info);
  const [snapshot,setSnapshot]=useState<ipc.DeviceSnapshot|null>(null);
  const [request,setRequest]=useState(loadDraft);
  useEffect(()=>{try{localStorage.setItem(draftKey,JSON.stringify(request));}catch{/* a draft is a convenience, never a requirement */}},[request]);
  const [settings,setSettings]=useState<ipc.SyncConnection|null>(null);
  const [preview,setPreview]=useState<ipc.SyncPairPreview|null>(null);
  const [probe,setProbe]=useState<ipc.SyncProbe|null>(null);
  const [busy,setBusy]=useState(false);
  const [message,setMessage]=useState("");
  /* What the three buttons in the fieldset answered. Separate from `message`,
     which belongs to the pause control at the top of the panel: an action's
     result has to appear where the action is. `Reconnect existing queue` put
     "This storage does not support that." three hundred pixels above the
     button that caused it, which reads as the panel having an opinion rather
     than as an answer. */
  const [outcome,setOutcome]=useState<{ role: "alert" | "status"; text: string } | null>(null);
  const [chosen,setChosen]=useState<{local:string;remote:string}|null>(null);
  const [path,setPath]=useState("");
  const [result,setResult]=useState("");
  const [deleting,setDeleting]=useState(false);
  /* Open the form on a connection that already exists only when asked. The
     panel's job once paired is to say what it is paired to, not to present six
     paths for retyping. */
  const [editing,setEditing]=useState(false);
  /* Seed once. The persisted pairing is the truth, and overwriting a field the
     owner is in the middle of typing — every poll, every fifteen seconds —
     would be a worse bug than the one this fixes. */
  const seeded=useRef(false);
  async function refresh() {
    const next=await ipc.deviceStatus();setSnapshot(next);
    setSettings(old=>old ?? next.connection);
  }
  /* Seeded here rather than in either fetch, because there are two: `refresh()`
     above runs after a button, and `poll()` below runs on mount and every
     fifteen seconds. Putting it in one of them means it happens for one of the
     two ways a snapshot arrives — which is exactly the bug this seeding is
     meant to end.

     Read the pairing back from where the pairing put it: the queue's store has
     held the source, mode and endpoint since it was written, and the connection
     has held the queue folder and the credential path. The form was the only
     place those existed for the reader, and a form empties. `mode` is
     deliberately left alone — the store keeps the coarser upload/receive, which
     cannot say which of the three the owner picked. */
  useEffect(()=>{
    const p=snapshot?.paired, c=snapshot?.connection;
    if(!p||!c||seeded.current)return;
    seeded.current=true;
    setRequest(r=>({...r,source:p.source,state_dir:c.state_dir,token_file:c.token_file,
      origin:p.origin,workspace:p.workspace,scope:p.scope,allow_private:p.allow_private}));
  },[snapshot]);
  /** The credential's name, never its path: the app remembers where, the panel says which. */
  const leaf=(path:string)=>path.slice(path.lastIndexOf("/")+1);
  useEffect(()=>{
    let alive=true, running=false;
    const poll=async()=>{
      if(running)return;running=true;
      try {
        await ipc.deviceConditions(await conditions());
        const next=await ipc.deviceStatus();
        if(alive){setSnapshot(next);setSettings(old=>old??next.connection);}
      } catch { /* Standalone browser and transient busy reads retain the view. */ }
      finally {running=false;}
    };
    void poll();const timer=setInterval(()=>void poll(),15000);
    window.addEventListener("online",poll);window.addEventListener("offline",poll);
    return()=>{alive=false;clearInterval(timer);window.removeEventListener("online",poll);window.removeEventListener("offline",poll);};
  },[]);
  async function task(work:()=>Promise<unknown>) {
    if(busy)return;setBusy(true);setOutcome(null);
    try {await work();await refresh();}
    catch(e){setOutcome({ role: "alert", text: errorText(ipc.asCoreError(e)) });try{await refresh();}catch{/* keep error */}}
    finally{setBusy(false);}
  }
  async function pick(key:"state_dir"|"source"|"token_file") {
    const value=await open({directory:key!=="token_file",multiple:false,title:t(`device.${key}`)});
    if(typeof value==="string")setRequest(r=>({...r,[key]:value}));
  }
  async function attach() {
    const c={...defaults,state_dir:request.state_dir,token_file:request.token_file};
    try { await ipc.deviceConfigure(c); }
    catch(e) {
      /* Reconnect attaches to a queue that has **already** been paired, so a
         fresh folder has nothing to attach to. The core answers `unsupported`,
         which renders as "This storage does not support that." — a sentence
         about the disk, for a button pressed in the wrong order, with no hint
         that the way out is the button immediately to its left. */
      if(ipc.asCoreError(e).code==="unsupported"){setOutcome({ role: "alert", text: t("device.attach.absent") });return false;}
      throw e;
    }
    setSettings(c);setPreview(null);
    return true;
  }
  async function pair() {
    await ipc.devicePair(request);
    if (!(await attach())) return;
    if(request.mode!=="upload")setPreview(await ipc.devicePreview());
    /* `task` clears the message and only writes one on failure, so a pairing
       that worked said nothing at all — indistinguishable from a button that
       did nothing. The phase in the summary moves too, but only after the next
       poll. */
    setOutcome({ role: "status", text: t("device.paired") });
  }
  /* The one remote call that runs with the workspace open, because "is the
     server there and does this credential work" is what people ask *before*
     they are willing to close everything and commit to a pairing. Until this
     existed the only way to find out was to press Create pairing and read one
     of three sentences that stand for about thirty causes. */
  async function test() {
    const found=await ipc.deviceProbe(request.origin,request.allow_private,request.token_file);
    setProbe(found);
    /* The credential decides the workspace; the field is the owner's copy of a
       name only the server knows. Filling an empty field is help — overwriting
       a different one is a surprise, so a mismatch is reported instead. */
    if(found.outcome==="granted"&&found.workspace&&!request.workspace)
      setRequest(r=>({...r,workspace:found.workspace!,scope:found.scope}));
  }
  /* Exhaustive over the generated union, so a variant added in Rust fails the
     TypeScript build rather than rendering its own key at the user
     (`tree.newNote.prompt` shipped exactly that way). The keys are literals, so
     tools/i18n-keys.py checks both languages have them. */
  const said:Record<ipc.SyncProbeOutcome,string>={
    address:t("device.probe.address"),
    credential_file:t("device.probe.credentialFile"),
    credential_shape:t("device.probe.credentialShape"),
    unreachable:t("device.probe.unreachable"),
    refused:t("device.probe.refused"),
    unexpected:t("device.probe.unexpected"),
    granted:t("device.probe.granted"),
  };
  /* The verdict, as a colour. Exhaustive over the generated union for the same
     reason `said` is: a variant added in Rust must pick a tone or fail the
     build. Three tones and not seven, because the only thing a colour can say
     here is *done*, *not your machine* and *something to fix on this one*. */
  const tone:Record<ipc.SyncProbeOutcome,string>={
    granted:"ok",
    refused:"no", unreachable:"no", unexpected:"no",
    address:"fix", credential_file:"fix", credential_shape:"fix",
  };
  /* A credential that works and needs server-side review is not a pass: the
     pairing will refuse it. Amber, not green. */
  const verdict=probe?(probe.outcome==="granted"&&probe.review?"fix":tone[probe.outcome]):"";
  const blocked=busy||!!workspace;
  /* The pair button has six preconditions and used to state none of them: it
     rendered grey, and a filled-in field changed nothing anyone could see. The
     panel now names what is still missing, because "disabled" is an answer to a
     question the person has not been allowed to ask yet. */
  const required=[["source","device.source"],["state_dir","device.state_dir"],["token_file","device.token_file"],["origin","device.server"],["workspace","device.remoteWorkspace"]] as const;
  const missing=[...(workspace?[t("device.missing.workspace")]:[]),
    ...required.filter(([key])=>!request[key]).map(([,label])=>t(label))];
  const conflicts=preview?.rows.some(r=>r.action==="conflict")||!!preview?.attachment_conflicts.length;
  const pairingForm = !snapshot?.paired || editing;
  const actionFeedback = outcome && (
    <p className="device-outcome" role={outcome.role}>{outcome.text}</p>
  );
  const phase=snapshot?.phase??"disabled";
  return <details className="device-sync">
    <summary>{t("device.title")} · <span role="status">{t(`device.phase.${phase}`)}</span>{snapshot?.connection&&` · ${t("device.counts",{pending:snapshot.pending,received:snapshot.unapplied})}`}</summary>
    <div className="device-body">
      <p>{t("device.explain")}</p>
      {snapshot?.connection&&<button onClick={()=>void ipc.devicePause().then(async()=>{const next=await ipc.deviceStatus();setSnapshot(next);setSettings(next.connection);}).catch(e=>setMessage(errorText(ipc.asCoreError(e))))}>{t("device.pause")}</button>}
      {snapshot?.reason&&<p role="status">{["offline","network_limited_or_unknown","power_limited_or_unknown","saved_receiver_changes","more_to_receive"].includes(snapshot.reason)?t(`device.reason.${snapshot.reason}`):snapshot.reason}</p>}
      {/* ADR-087: nothing is purged, so this is the only notice before the server
          refuses a publication with 507. From 80%, never at the ceiling. */}
      {snapshot?.capacity_percent!=null&&snapshot.capacity_percent>=80&&<p role="status" className="device-capacity">{t("device.capacity",{percent:snapshot.capacity_percent})}</p>}
      {!!message&&<p role="status" aria-live="polite">{message}</p>}
      {/* Paired: say what to, and keep the six paths out of the way until the
          owner asks for them. The credential appears by name only — the app
          remembers where it is, and the panel has no reason to keep its
          location on screen once it has been chosen. */}
      {snapshot?.paired&&!editing&&<div className="device-paired">
        <p>{t("device.pairedTo",{workspace:snapshot.paired.workspace,origin:snapshot.paired.origin})}</p>
        <dl className="device-summary">
          <dt>{t("device.source")}</dt><dd>{snapshot.paired.source}</dd>
          {!!snapshot.connection&&<><dt>{t("device.state_dir")}</dt><dd>{snapshot.connection.state_dir}</dd></>}
          {!!snapshot.connection&&<><dt>{t("device.credentialName")}</dt><dd>{leaf(snapshot.connection.token_file)}</dd></>}
          {!!snapshot.paired.scope&&<><dt>{t("device.scope")}</dt><dd>{snapshot.paired.scope}</dd></>}
        </dl>
        <button type="button" onClick={()=>setEditing(true)}>{t("device.change")}</button>
      </div>}
      {snapshot?.paired&&snapshot.connection&&!editing&&<DeviceList/>}
      {pairingForm&&<SignIn
        allowPrivate={request.allow_private}
        signedIn={request.token_file.startsWith("keychain:")}
        onPaired={paired=>setRequest(r=>({...r,origin:paired.origin,workspace:paired.workspace,token_file:paired.token_file}))}
        onSignedOut={()=>setRequest(r=>r.token_file.startsWith("keychain:")?{...r,token_file:""}:r)}
      />}
      {pairingForm&&<fieldset disabled={busy}><legend>{t("device.connection")}</legend>
        <div className="device-fields">
          {(["source","state_dir","token_file"] as const).map(key=><label key={key}>{t(`device.${key}`)}<span><input value={request[key]} onChange={e=>setRequest({...request,[key]:e.target.value})}/><button type="button" onClick={()=>void pick(key)} aria-label={t("device.chooseField",{field:t(`device.${key}`)})}>{t("device.choose")}</button></span></label>)}
          <label>{t("device.server")}<input type="url" placeholder="https://notes.example.com" value={request.origin} onChange={e=>setRequest({...request,origin:e.target.value})}/></label>
          <label>{t("device.remoteWorkspace")}<input value={request.workspace} onChange={e=>setRequest({...request,workspace:e.target.value})}/></label>
          <label>{t("device.scope")}<input value={request.scope??""} onChange={e=>setRequest({...request,scope:e.target.value||null})}/></label>
          <label>{t("device.mode")}<select value={request.mode} onChange={e=>setRequest({...request,mode:e.target.value})}>{["upload","download","reconcile"].map(m=><option key={m} value={m}>{t(`device.mode.${m}`)}</option>)}</select></label>
        </div>
        <label><input type="checkbox" checked={request.allow_private} onChange={e=>setRequest({...request,allow_private:e.target.checked})}/>{t("device.private")}</label>
        <div className="device-actions"><button disabled={busy||!request.origin||!request.token_file} onClick={()=>void task(test)}>{busy?t("device.testing"):t("device.test")}</button><button disabled={busy||missing.length>0} onClick={()=>void task(pair)}>{t("device.pair")}</button><button disabled={busy||!request.state_dir||!request.token_file} onClick={()=>void task(attach)}>{t("device.attach")}</button></div>
        {actionFeedback}
        {probe&&<p role="status" className={`device-probe ${verdict}`}>{said[probe.outcome]}
          {probe.status!==null&&` (HTTP ${probe.status})`}
          {probe.outcome==="granted"&&` · ${t("device.probe.workspace",{name:probe.workspace??""})}`}
          {probe.outcome==="granted"&&!!probe.scope&&` · ${t("device.probe.scope",{path:probe.scope})}`}
          {probe.outcome==="granted"&&probe.review&&` · ${t("device.probe.review")}`}
          {probe.outcome==="granted"&&!!request.workspace&&probe.workspace!==request.workspace&&` · ${t("device.probe.mismatch",{name:probe.workspace??""})}`}
        </p>}
        {!!missing.length&&<p role="status" className="device-missing">{t("device.missing")} {missing.join(" · ")}</p>}
        {!!workspace&&<p>{t("device.closeFirst")}</p>}
      </fieldset>}
      {settings&&<fieldset disabled={busy}><legend>{t("device.schedule")}</legend>
        <p>{settings.state_dir}</p>
        <label><input type="checkbox" checked={settings.enabled} onChange={e=>setSettings({...settings,enabled:e.target.checked})}/>{t("device.enabled")}</label>
        <label>{t("device.interval")}<input type="number" min={120} max={3600} value={settings.interval_seconds} onChange={e=>setSettings({...settings,interval_seconds:Number(e.target.value)})}/></label>
        <label><input type="checkbox" checked={settings.allow_metered} onChange={e=>setSettings({...settings,allow_metered:e.target.checked})}/>{t("device.metered")}</label>
        <label><input type="checkbox" checked={settings.allow_battery} onChange={e=>setSettings({...settings,allow_battery:e.target.checked})}/>{t("device.battery")}</label>
        {snapshot?.receive&&<label><input type="checkbox" checked={settings.capture_saved} onChange={e=>setSettings({...settings,capture_saved:e.target.checked})}/>{t("device.captureSaved")}</label>}
        {snapshot?.receive&&<label><input type="checkbox" checked={settings.capture_new} onChange={e=>setSettings({...settings,capture_new:e.target.checked})}/>{t("device.captureNew")}</label>}
        {snapshot?.receive&&<label><input type="checkbox" checked={settings.capture_renames} onChange={e=>setSettings({...settings,capture_renames:e.target.checked})}/>{t("device.captureRenames")}</label>}
        <div className="device-actions"><button onClick={()=>void task(()=>ipc.deviceConfigure(settings))}>{t("device.save")}</button><button onClick={()=>void task(async()=>{await ipc.deviceConditions(await conditions());await ipc.deviceRun();})}>{t("device.run")}</button><button disabled={blocked||!snapshot?.receive} onClick={()=>void task(async()=>setPreview(await ipc.devicePreview()))}>{t("device.preview")}</button><button disabled={blocked||!snapshot?.receive||!!preview} onClick={()=>void task(()=>ipc.deviceApply())}>{t("device.apply")}</button></div>
      </fieldset>}
      {!pairingForm && actionFeedback}
      {preview&&<section><h3>{t("device.review")}</h3><ul>{preview.rows.map((row,i)=><li key={i}>{t(`device.action.${row.action}`)} — {row.path}</li>)}{preview.attachment_conflicts.map(p=><li key={p}>{t("device.action.conflict")} — {p}</li>)}</ul><button disabled={blocked||conflicts} onClick={()=>void task(async()=>{await ipc.deviceConfirm(preview.confirmation);setPreview(null);})}>{t("device.confirm")}</button></section>}
      {!!snapshot?.conflicts.length&&<section><h3>{t("device.conflicts")}</h3><button disabled={blocked} onClick={()=>void task(()=>ipc.deviceRecapture())}>{t("device.recapture")}</button><ul>{snapshot.conflicts.map((c,i)=><li key={i}>{snapshot.history.find(r=>r.note===c.note)?.path??c.note} {c.collision?t("device.collision"):<button disabled={busy} onClick={()=>{setChosen(c);setPath(snapshot.history.find(r=>r.id===c.local)?.path??"");setResult("");setDeleting(false);}}>{t("device.resolve")}</button>}</li>)}</ul></section>}
      {chosen&&<fieldset disabled={busy}><legend>{t("device.resolve")}</legend>
        <label>{t("device.resultPath")}<input value={path} onChange={e=>setPath(e.target.value)}/></label>
        <label><input type="checkbox" checked={deleting} onChange={e=>setDeleting(e.target.checked)}/>{t("device.deleteChoice")}</label>
        {!deleting&&<label>{t("device.resultFile")}<input value={result} onChange={e=>setResult(e.target.value)}/><button onClick={()=>void open({multiple:false,directory:false}).then(p=>{if(typeof p==="string")setResult(p);})}>{t("device.choose")}</button></label>}
        <button disabled={blocked||!path||(!deleting&&!result)} onClick={()=>void task(async()=>{await ipc.deviceResolve(chosen.local,chosen.remote,path,deleting?null:result);setChosen(null);setMessage(t("device.resolved"));})}>{t("device.stageChoice")}</button>
      </fieldset>}
      {!!snapshot?.history.length&&<section><h3>{t("device.history")}</h3><ul className="device-history">{snapshot.history.map((r,i)=><li key={`${r.id}-${i}`}><span title={r.id}>{r.path} · {t(r.deleted?"device.deleted":r.branch?"device.branch":r.pending?"device.queued":"device.received")}</span><div className="device-actions">
        {!r.deleted&&<button disabled={busy} onClick={()=>void task(async()=>setMessage(await ipc.deviceExport(r.id)))}>{t("device.export")}</button>}
        {snapshot.receive&&!r.pending&&<button disabled={blocked} onClick={()=>void task(()=>ipc.deviceCapture(r.note))}>{t("device.capture")}</button>}
        {snapshot.receive&&!r.pending&&r.resolution&&<button disabled={blocked} onClick={()=>void task(()=>ipc.deviceApply(r.id))}>{t("device.applyChoice")}</button>}
        {r.attachments.map(a=><button key={a} disabled={busy} onClick={()=>void task(async()=>setMessage(await ipc.deviceExport(r.id,a)))}>{t("device.exportAsset",{path:a})}</button>)}
      </div></li>)}</ul></section>}
    </div>
  </details>;
}
