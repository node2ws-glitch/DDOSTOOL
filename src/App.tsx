import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Probe = { host: string; port: number; reachable: boolean; latency_ms: number | null; checked_at: string; error: string | null };\ntype MinecraftStatus = { host: string; port: number; online: boolean; latency_ms: number | null; version: string | null; protocol: number | null; players_online: number | null; players_max: number | null; motd: string | null; checked_at: string; error: string | null };

const DEFAULT_HOST = "103.98.194.81";
const DEFAULT_PORT = 25565;

export default function App() {
  const [host, setHost] = useState(DEFAULT_HOST);
  const [port, setPort] = useState(String(DEFAULT_PORT));
  const [interval, setIntervalValue] = useState("2000");
  const [running, setRunning] = useState(false);
  const [latest, setLatest] = useState<Probe | null>(null);
  const [history, setHistory] = useState<Probe[]>([]);
  const [error, setError] = useState("");\n  const [mcStatus, setMcStatus] = useState<MinecraftStatus | null>(null);\n  const [statusLoading, setStatusLoading] = useState(false);
  const timer = useRef<number | undefined>(undefined);
  const busy = useRef(false);

  const probe = async () => {
    if (busy.current) return;
    busy.current = true;
    try {
      const result = await invoke<Probe>("probe_target", {
        host: host.trim(), port: Number(port), timeoutMs: 1500
      });
      setLatest(result);
      setHistory(old => [result, ...old].slice(0, 40));
      setError("");
    } catch (e) {
      setError(String(e));
    } finally {
      busy.current = false;
    }
  };

  const checkMinecraftStatus = async () => {\n    setStatusLoading(true);\n    setError("");\n    try {\n      const result = await invoke<MinecraftStatus>("minecraft_status", { host: host.trim(), port: Number(port), timeoutMs: 2500 });\n      setMcStatus(result);\n    } catch (e) { setMcStatus(null); setError(String(e)); }\n    finally { setStatusLoading(false); }\n  };\n\n  const stop = () => {
    if (timer.current !== undefined) window.clearInterval(timer.current);
    timer.current = undefined;
    setRunning(false);
  };

  const start = () => {
    const p = Number(port), ms = Number(interval);
    if (!host.trim() || !Number.isInteger(p) || p < 1 || p > 65535) {
      setError("Enter a valid host and port (1–65535)."); return;
    }
    if (!Number.isInteger(ms) || ms < 1000 || ms > 60000) {
      setError("Probe interval must be between 1,000 and 60,000 ms."); return;
    }
    setError("");
    setRunning(true);
    void probe();
    timer.current = window.setInterval(() => void probe(), ms);
  };

  useEffect(() => () => { if (timer.current !== undefined) window.clearInterval(timer.current); }, []);

  const successCount = history.filter(x => x.reachable).length;
  const avg = history.filter(x => x.latency_ms !== null);
  const average = avg.length ? avg.reduce((n, x) => n + (x.latency_ms || 0), 0) / avg.length : null;

  return <main className="shell">
    <header className="topbar">
      <div className="brand"><div className="brand-mark">D</div><div><strong>DDOSTOOL</strong><span>VELOCITYGUARD · NETWORK DIAGNOSTICS</span></div></div>
      <div className="status"><i className={running ? "pulse live" : "pulse"} />{running ? "MONITORING" : "IDLE"}</div>
    </header>
    <section className="hero">
      <div><p className="eyebrow">PROXY HEALTH CENTER</p><h1>Know your network.<br/><em>Stay in control.</em></h1>
      <p className="sub">Minecraft Java status checks and low-rate TCP reachability monitoring for your selected server.</p></div>
      <div className="hero-chip"><span>SAFE MODE</span><b>ON</b><small>One connection per interval</small></div>
    </section>
    <section className="metrics">
      <article className="metric"><span>LAST CHECK</span><strong>{latest ? (latest.reachable ? "ONLINE" : "OFFLINE") : "—"}</strong><small>{latest ? new Date(latest.checked_at).toLocaleTimeString() : "Waiting for first probe"}</small></article>
      <article className="metric"><span>TCP CONNECT</span><strong>{latest?.latency_ms != null ? `${latest.latency_ms.toFixed(1)}<small> ms</small>` : "—"}</strong><small>Latest connection latency</small></article>
      <article className="metric"><span>SUCCESS RATE</span><strong>{history.length ? `${Math.round(successCount / history.length * 100)}%` : "—"}</strong><small>{successCount} of {history.length} recent checks</small></article>
      <article className="metric"><span>AVERAGE LATENCY</span><strong>{average !== null ? `${average.toFixed(1)}<small> ms</small>` : "—"}</strong><small>Recent successful checks</small></article>
    </section>
    <section className="panel">
      <div className="panel-head"><div><p className="eyebrow">TARGET CONFIGURATION</p><h2>Connection monitor</h2></div><span className="tag">TCP · LOW RATE</span></div>
      <div className="fields">
        <label>HOST / IP<input value={host} onChange={e => setHost(e.target.value)} disabled={running} spellCheck={false}/></label>
        <label>PORT<input value={port} onChange={e => setPort(e.target.value)} disabled={running} inputMode="numeric"/></label>
        <label>INTERVAL (MS)<input value={interval} onChange={e => setIntervalValue(e.target.value)} disabled={running} inputMode="numeric"/></label>
      </div>
      <div className="actions"><button className="primary" onClick={start} disabled={running}>Start monitoring</button><button className="secondary" onClick={stop} disabled={!running}>Stop</button><button className="secondary" onClick={checkMinecraftStatus} disabled={running || statusLoading}>{statusLoading ? "Checking..." : "Minecraft status"}</button><button className="ghost" onClick={() => { setHistory([]); setLatest(null); setMcStatus(null); setError(""); }} disabled={running || statusLoading}>Clear history</button></div>
      {error && <p className="error">{error}</p>}\n      {mcStatus && <div className="mc-status"><div className="mc-status-head"><strong>{mcStatus.online ? "Minecraft server is online" : "Server offline"}</strong><span className="state ok">{mcStatus.online ? "JAVA STATUS OK" : "OFFLINE"}</span></div><div className="mc-grid"><div><small>VERSION</small><b>{mcStatus.version || "Unknown"}</b></div><div><small>PLAYERS</small><b>{mcStatus.players_online ?? "—"} / {mcStatus.players_max ?? "—"}</b></div><div><small>STATUS PING</small><b>{mcStatus.latency_ms?.toFixed(1) ?? "—"} ms</b></div></div>{mcStatus.motd && <p className="motd">{mcStatus.motd}</p>}</div>}
      <p className="notice">Safety limit: minimum 1-second interval, maximum 1 probe per interval. Minecraft status reads public server metadata; TCP monitoring checks reachability. Neither simulates players or measures capacity.</p>
    </section>
    <section className="panel history">
      <div className="panel-head"><div><p className="eyebrow">LIVE ACTIVITY</p><h2>Recent checks</h2></div><span className="count">{history.length} / 40</span></div>
      {history.length === 0 ? <div className="empty">No checks yet. Start monitoring to collect connection data.</div> :
        <div className="table-wrap"><table><thead><tr><th>STATUS</th><th>TIME</th><th>TARGET</th><th>LATENCY</th><th>DETAIL</th></tr></thead><tbody>
          {history.map((item, i) => <tr key={item.checked_at + i}><td><span className={item.reachable ? "state ok" : "state bad"}>{item.reachable ? "REACHABLE" : "FAILED"}</span></td><td>{new Date(item.checked_at).toLocaleTimeString()}</td><td>{item.host}:{item.port}</td><td>{item.latency_ms === null ? "—" : `${item.latency_ms.toFixed(1)} ms`}</td><td>{item.error || "TCP connection accepted"}</td></tr>)}
        </tbody></table></div>}
    </section>
    <footer><span>DDOSTOOL <b>·</b> BUILT FOR RESPONSIBLE SERVER OPERATORS</span><span>DIAGNOSTICS ONLY — NO FLOODING</span></footer>
  </main>;
}