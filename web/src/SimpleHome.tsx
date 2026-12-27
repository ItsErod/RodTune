import { useState, type ReactNode } from "react";
import { AnimatePresence, motion } from "motion/react";
import type { CardAction } from "./cardActions";
import { easyFixes, nextSteps, scoreWord } from "./easyPlan";
import { Decode } from "./Matrix";
import { CountUp } from "./ScanMotion";
import type { ScanReport } from "./types";

export type FixRunItem = { fix: string; title: string; state: "waiting" | "working" | "done" | "failed"; message?: string };
export type FixRun = { items: FixRunItem[]; running: boolean; beforeScore: number; backupIds: string[] };

const rise = { initial: { opacity: 0, y: 14 }, animate: { opacity: 1, y: 0 } };

export function ConnectHome({
  downloadUrl,
  helperReachable,
  busy,
  ready,
  pairingCode,
  onPairingCode,
  onPair,
  displayName,
  onName,
  autoSend,
  onAutoSend,
  onDemo
}: {
  downloadUrl: string;
  helperReachable: boolean;
  busy: boolean;
  ready: boolean;
  pairingCode: string;
  onPairingCode: (code: string) => void;
  onPair: () => void;
  displayName: string;
  onName: (name: string) => void;
  autoSend: boolean;
  onAutoSend: (on: boolean) => void;
  onDemo: () => void;
}) {
  const [downloaded, setDownloaded] = useState(false);
  const onWindows = /Windows/i.test(navigator.userAgent);
  const step = helperReachable ? 3 : downloaded ? 2 : 1;

  const codeForm = (
    <form className="mt-4 flex flex-wrap gap-3" onSubmit={(event) => { event.preventDefault(); onPair(); }}>
      <input className="rt-input w-40 text-center font-mono text-xl uppercase tracking-[0.2em]" aria-label="6-character code" maxLength={6} value={pairingCode} onChange={(event) => onPairingCode(event.target.value.toUpperCase())} placeholder="ABC123" />
      <button className="rt-button" disabled={busy || !ready || pairingCode.length < 6}>Connect</button>
    </form>
  );

  return (
    <div className="space-y-6">
      <motion.section {...rise} className="py-6 md:py-10">
        <h1 className="rt-title max-w-3xl"><Decode text="Make your PC run games better." /></h1>
        <p className="mt-5 max-w-xl text-lg leading-8 text-zinc-300">RodTune checks your PC, tells you what's slowing it down, and fixes the easy things for you. You don't need to know anything about computers.</p>
        {onWindows ? (
          <div className="mt-8 flex flex-wrap items-center gap-x-6 gap-y-4">
            {!helperReachable && <a className="rt-button rt-button-big" href={downloadUrl} onClick={() => setDownloaded(true)}>{downloaded ? "Download again" : "Download RodTune"}</a>}
            <button className="rt-link" onClick={onDemo}>See an example first</button>
          </div>
        ) : (
          <div className="rt-panel mt-8 max-w-xl">
            <p className="text-lg font-semibold">Open this page on your gaming PC</p>
            <p className="mt-2 text-zinc-300">RodTune only works on Windows. On that PC, go to <strong className="font-mono text-zinc-100">rodtune.erod.dev</strong></p>
            <button className="rt-link mt-4" onClick={onDemo}>See an example here</button>
          </div>
        )}
      </motion.section>

      {helperReachable ? (
        <motion.section {...rise} className="rt-panel" aria-live="polite">
          <h2 className="text-xl font-semibold">RodTune is running. Type its code to connect.</h2>
          <p className="mt-2 text-zinc-300">Find the RodTune icon next to the clock at the bottom of your screen (you may need to click the small ^ arrow). Rest your mouse on it to see the 6-character code.</p>
          {codeForm}
        </motion.section>
      ) : onWindows && (
        <ol className="grid gap-4 md:grid-cols-3">
          <Step number={1} current={step} title="Download it">Click the green button. If your browser asks, choose to keep the file.</Step>
          <Step number={2} current={step} title="Open the file">
            Find RodTune-Helper in your Downloads folder and double-click it. Windows may show a blue warning because RodTune is new and unsigned. To continue, click <Key>More info</Key> then <Key>Run anyway</Key>.
          </Step>
          <Step number={3} current={step} title="That's it">RodTune checks your PC and opens your results. Nothing is changed until you say so.</Step>
        </ol>
      )}

      {onWindows && (
        <section className="rt-panel">
          <label className="flex items-start gap-3">
            <input className="rt-check mt-1" type="checkbox" checked={autoSend} onChange={(event) => onAutoSend(event.target.checked)} />
            <span>
              <span className="font-semibold">Send my results to Erod</span>
              <span className="mt-1 block text-sm text-zinc-400">Erod made RodTune and can help you with the results. This sends your name, your PC's parts, your score and what was found.</span>
            </span>
          </label>
          {autoSend && (
            <label className="mt-4 block text-sm text-zinc-300">
              Your name or Discord name
              <input className="rt-input mt-1 block w-full max-w-sm" value={displayName} onChange={(event) => onName(event.target.value)} placeholder="So Erod knows who you are" />
            </label>
          )}
          <p className="mt-4 text-sm text-zinc-400">Results are also saved to your history, which you can delete.</p>
        </section>
      )}

      {onWindows && (
        <div className="space-y-3 text-zinc-300">
          <details className="rt-fold">
            <summary>Is this safe?</summary>
            <p>RodTune doesn't touch your games or their anti-cheat. It only changes something when you click a button, and it removes itself after an hour of not being used. Anyone can <a className="underline" href="https://github.com/ItsErod/RodTune">read its code</a>.</p>
          </details>
          {!helperReachable && (
            <details className="rt-fold">
              <summary>I opened it but nothing happened</summary>
              <div>
                <p>Try double-clicking the file again. If this page still doesn't change, look for the RodTune icon next to the clock, rest your mouse on it, and type the code it shows here.</p>
                {codeForm}
              </div>
            </details>
          )}
        </div>
      )}
    </div>
  );
}

function Key({ children }: { children: ReactNode }) {
  return <strong className="whitespace-nowrap rounded border border-zinc-600 bg-zinc-900 px-1.5 py-0.5 text-sm text-zinc-100">{children}</strong>;
}

function Step({ number, current, title, children }: { number: number; current: number; title: string; children: ReactNode }) {
  const state = number < current ? "done" : number === current ? "now" : "later";
  return (
    <li className={`rt-panel rt-step rt-step-${state}`} aria-current={state === "now" ? "step" : undefined}>
      <span className="rt-step-number" aria-hidden="true">{state === "done" ? "✓" : number}</span>
      <h2 className="mt-4 text-lg font-semibold">{title}</h2>
      <p className="mt-2 leading-7 text-zinc-300">{children}</p>
    </li>
  );
}

export function SimpleHome({
  report,
  busy,
  run,
  startupPanel,
  shareLabel,
  onRun,
  onUndoRun,
  onAction,
  onRescan,
  onShare,
  onFullView,
  onFinish
}: {
  report: ScanReport;
  busy: boolean;
  run: FixRun | null;
  startupPanel: ReactNode;
  shareLabel: string;
  onRun: () => void;
  onUndoRun: () => void;
  onAction: (action: CardAction) => void;
  onRescan: () => void;
  onShare: () => void;
  onFullView: () => void;
  onFinish: () => void;
}) {
  const [appsOpen, setAppsOpen] = useState(false);
  const fixes = easyFixes(report);
  const { shown, hidden } = nextSteps(report);

  function act(action: CardAction) {
    if (action.kind === "guide") {
      setAppsOpen((open) => !open);
      return;
    }
    onAction(action);
  }

  return (
    <div className="space-y-10">
      <section className="grid items-center gap-8 py-4 md:grid-cols-[1fr_auto]">
        <div className="order-2 md:order-1">
          <ResultHeading report={report} run={run} fixCount={fixes.length} nextCount={shown.length} />
          {run ? (
            <RunList run={run} />
          ) : fixes.length > 0 ? (
            <ul className="mt-6 space-y-4">
              {fixes.map((item, index) => (
                <motion.li key={item.fix} initial={{ opacity: 0, x: -14 }} animate={{ opacity: 1, x: 0 }} transition={{ delay: 0.25 + index * 0.12 }} className="flex gap-3">
                  <span className="mt-0.5 font-mono text-emerald-400" aria-hidden="true">&gt;</span>
                  <span><span className="font-semibold">{item.title}</span><span className="block text-sm leading-6 text-zinc-400">{item.note}</span></span>
                </motion.li>
              ))}
            </ul>
          ) : null}
          <div className="mt-8 flex flex-wrap items-center gap-x-6 gap-y-4">
            {!run && fixes.length > 0 && <button className="rt-button rt-button-big rt-button-pulse" disabled={busy} onClick={onRun}>{fixes.length === 1 ? "Fix this for me" : `Fix these ${fixes.length} things for me`}</button>}
            {run && !run.running && run.backupIds.length > 0 && <button className="rt-button rt-button-quiet" disabled={busy} onClick={onUndoRun}>Put it all back</button>}
            {!run?.running && <button className="rt-link" disabled={busy} onClick={onRescan}>Check again</button>}
          </div>
          {!run && fixes.length > 0 && <p className="mt-4 text-sm text-zinc-400">Changed your mind later? One click puts it all back.</p>}
        </div>
        <ScoreDial score={report.healthScore} />
      </section>

      {shown.length > 0 && !run?.running && (
        <section aria-labelledby="next-title">
          <h2 id="next-title" className="text-2xl font-semibold">Things only you can decide</h2>
          <p className="mt-1 text-zinc-400">None of these are urgent. Skip anything you're not sure about.</p>
          <ul className="mt-5 grid gap-4 md:grid-cols-2">
            {shown.map((step, index) => (
              <motion.li key={step.id} {...rise} transition={{ delay: index * 0.08 }} className="rt-panel flex flex-col">
                <p className="text-sm text-emerald-400">{step.tag}</p>
                <h3 className="mt-1 text-lg font-semibold">{step.title}</h3>
                <p className="mb-5 mt-2 leading-7 text-zinc-300">{step.text}</p>
                {step.action && (
                  <button className="rt-button rt-button-quiet mt-auto self-start" disabled={busy} aria-expanded={step.action.kind === "guide" ? appsOpen : undefined} onClick={() => act(step.action!)}>
                    {step.action.kind === "guide" && appsOpen ? "Hide apps" : step.action.label}
                  </button>
                )}
              </motion.li>
            ))}
          </ul>
        </section>
      )}

      <AnimatePresence>
        {appsOpen && <motion.div initial={{ opacity: 0, y: 14 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }}>{startupPanel}</motion.div>}
      </AnimatePresence>

      <section className="flex flex-wrap items-center gap-x-6 gap-y-4 border-t border-zinc-800 pt-6">
        <button className="rt-button rt-button-quiet" disabled={busy} onClick={onShare}>{shareLabel}</button>
        <button className="rt-link" onClick={onFullView}>{hidden > 0 ? `See all the technical details (${hidden} more)` : "See all the technical details"}</button>
        <button className="rt-link" disabled={busy} onClick={onFinish}>I'm finished, close RodTune</button>
      </section>
    </div>
  );
}

function ResultHeading({ report, run, fixCount, nextCount }: { report: ScanReport; run: FixRun | null; fixCount: number; nextCount: number }) {
  let title = "Your PC is set up well.";
  let text = "RodTune didn't find anything it needs to fix for you.";
  if (run?.running) {
    title = "Fixing your PC...";
    text = "This can take a minute. Leave this page open.";
  } else if (run) {
    const done = run.items.filter((item) => item.state === "done").length;
    const failed = run.items.length - done;
    title = failed === 0 ? "All done." : done > 0 ? "Mostly done." : "That didn't work.";
    text = failed > 0
      ? `${done} of ${run.items.length} worked. The rest were left alone.`
      : report.healthScore > run.beforeScore
        ? `Your score went from ${run.beforeScore} to ${report.healthScore}. Go play something!`
        : "Everything was changed. Go play something!";
  } else if (fixCount > 0) {
    title = fixCount === 1 ? "RodTune can fix 1 thing right now." : `RodTune can fix ${fixCount} things right now.`;
    text = "Click the green button and RodTune does the rest.";
  } else if (nextCount > 0) {
    title = "Your settings look good.";
    text = nextCount === 1 ? "There's nothing for RodTune to fix, but 1 thing below is worth a look." : `There's nothing for RodTune to fix, but ${nextCount} things below are worth a look.`;
  }
  return (
    <div aria-live="polite">
      <h1 className="rt-title rt-title-small"><Decode text={title} /></h1>
      <p className="mt-3 text-lg text-zinc-300">{text}</p>
    </div>
  );
}

function RunList({ run }: { run: FixRun }) {
  return (
    <ul className="mt-6 space-y-3">
      {run.items.map((item) => (
        <li key={item.fix} className={`rt-run rt-run-${item.state}`}>
          <span className="rt-run-mark" aria-hidden="true">{item.state === "done" ? "✓" : item.state === "failed" ? "!" : item.state === "working" ? <span className="fix-spinner" /> : ""}</span>
          <span>
            {item.title}
            <span className="sr-only">{item.state === "done" ? ", done" : item.state === "failed" ? ", did not work" : item.state === "working" ? ", working" : ", waiting"}</span>
            {item.message && <span className="block text-sm text-zinc-400">{item.message}</span>}
          </span>
        </li>
      ))}
    </ul>
  );
}

function ScoreDial({ score }: { score: number }) {
  const radius = 88;
  const around = 2 * Math.PI * radius;
  return (
    <div className="order-1 flex flex-col items-center md:order-2" role="img" aria-label={`Gaming score ${score} out of 100. ${scoreWord(score)}.`}>
      <svg className="rt-dial" width="220" height="220" viewBox="0 0 220 220" aria-hidden="true">
        <circle cx="110" cy="110" r={radius} fill="rgba(2, 10, 6, 0.85)" stroke="#143524" strokeWidth="10" strokeDasharray="3 6" />
        <motion.circle cx="110" cy="110" r={radius} fill="none" stroke="#39ff88" strokeWidth="10" strokeDasharray={around} initial={{ strokeDashoffset: around }} animate={{ strokeDashoffset: around * (1 - score / 100) }} transition={{ duration: 1.1, ease: [0.22, 1, 0.36, 1] }} transform="rotate(-90 110 110)" />
        <text x="110" y="118" textAnchor="middle" fill="#eafff2" fontSize="58" fontWeight="600"><CountUp value={score} /></text>
        <text x="110" y="144" textAnchor="middle" fill="#8fb8a0" fontSize="15">out of 100</text>
      </svg>
      <p className="mt-2 text-lg font-semibold" aria-hidden="true">{scoreWord(score)}</p>
    </div>
  );
}
