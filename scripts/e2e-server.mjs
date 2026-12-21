import { execFileSync, spawn } from "node:child_process";
import { once } from "node:events";
import { readdirSync, readFileSync } from "node:fs";
import { setTimeout } from "node:timers/promises";

// Lines of "pid ppid" from Linux's procfs, for when `ps` is missing or fails.
const procTable = () =>
  readdirSync("/proc")
    .filter((entry) => /^\d+$/.test(entry))
    .map((pid) => {
      try {
        const stat = readFileSync(`/proc/${pid}/stat`, "utf8");
        // The command name in parentheses can hold spaces; the parent PID is the
        // second field after it.
        return `${pid} ${stat.slice(stat.lastIndexOf(")") + 2).split(" ")[1]}`;
      } catch {
        return ""; // It exited, or its stat file is unreadable.
      }
    })
    .join("\n");

const descendantsOf = (pid) => {
  let table;
  try {
    table = execFileSync("ps", ["-A", "-o", "pid=", "-o", "ppid="], { encoding: "utf8" });
  } catch {
    try {
      table = procTable();
    } catch {
      // Without `ps` or procfs, stop only the direct child, as before.
      return [];
    }
  }
  const childrenOf = new Map();
  for (const line of table.split("\n")) {
    if (!line.trim()) continue;
    const [child, parent] = line.trim().split(/\s+/).map(Number);
    childrenOf.set(parent, [...(childrenOf.get(parent) ?? []), child]);
  }
  const descendants = [];
  const queue = [pid];
  while (queue.length > 0) {
    for (const child of childrenOf.get(queue.shift()) ?? []) {
      descendants.push(child);
      queue.push(child);
    }
  }
  return descendants;
};

// Signals the server and, on Linux and macOS, every process under it.
// Signalling only the direct child can leave the runner waiting forever: a pnpm
// that hands off to the `packageManager` version waits for it synchronously and
// doesn't pass the signal on (pnpm/pnpm#9948).
export const stopDirectServer = async (server, signal = "SIGTERM", timeout = 5_000) => {
  if (server.exitCode !== null || server.signalCode !== null) {
    return;
  }
  const exited = once(server, "exit").then(() => true);
  const descendants = process.platform === "win32" ? [] : descendantsOf(server.pid);
  server.kill(signal);
  for (const pid of descendants) {
    try {
      process.kill(pid, signal);
    } catch {
      // It exited after `ps` listed it.
    }
  }
  if (await Promise.race([exited, setTimeout(timeout, false, { ref: false })])) return;
  server.kill("SIGKILL");
  for (const pid of descendants) {
    try {
      process.kill(pid, "SIGKILL");
    } catch {
      // It exited after the initial signal.
    }
  }
  if (!(await Promise.race([exited, setTimeout(timeout, false, { ref: false })]))) {
    throw new Error("Dev server did not exit after forced shutdown");
  }
};

export const spawnServer = (command, args, options) =>
  spawn(command, args, { stdio: "inherit", ...options, detached: process.platform !== "win32" });

// Detached servers no longer receive terminal signals directly.
export const cleanupOnSignals = (cleanup, signals) => {
  if (process.platform === "win32") return;
  for (const signal of signals) {
    process.once(signal, () => {
      cleanup(signal)
        .catch(console.error)
        .finally(() => process.kill(process.pid, signal));
    });
  }
};

const stopServerOnce = async (server, signal, platform) => {
  const running = server.exitCode === null && server.signalCode === null;
  if (platform === "win32") {
    if (!running) return;
    const exited = once(server, "exit");
    server.kill(signal);
    await exited;
    return;
  }

  if (!(server.pid > 1)) return;
  // The group can outlive its launcher, but a delayed first cleanup can hit a reused group ID.
  try {
    process.kill(-server.pid, signal);
  } catch (error) {
    if (error.code !== "ESRCH") throw error;
  }
  if (!running) return;
  const exited = once(server, "exit").then(() => true);
  if (await Promise.race([exited, setTimeout(5000, false, { ref: false })])) return;
  try {
    process.kill(-server.pid, "SIGKILL");
  } catch (error) {
    if (error.code !== "ESRCH") throw error;
  }
  if (!(await Promise.race([exited, setTimeout(5000, false, { ref: false })]))) {
    throw new Error("Dev server did not exit after forced shutdown");
  }
};

const serverStops = new WeakMap();

export const stopServer = (server, signal, platform = process.platform) => {
  let stopped = serverStops.get(server);
  if (!stopped) {
    stopped = stopServerOnce(server, signal, platform);
    serverStops.set(server, stopped);
  }
  return stopped;
};
