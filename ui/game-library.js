"use strict";
let installedGamesPromise;
const GAME_PATH_OVERRIDES_KEY = "optimaizer.gamePaths.v1";
function gamePathKey(game) { return `${(game.source || "").toLowerCase()}|${(game.name || game.exe || "").toLowerCase()}`; }
function gamePathOverrides() {
  try {
    const value = JSON.parse(localStorage.getItem(GAME_PATH_OVERRIDES_KEY) || "{}");
    return value && typeof value === "object" && !Array.isArray(value) ? value : {};
  } catch { return {}; }
}
async function installedGames(refresh = false) {
  if (refresh) installedGamesPromise = null;
  if (!installedGamesPromise) installedGamesPromise = invoke("list_installed_games").catch((e) => { installedGamesPromise = null; throw e; });
  const [games, priorities, gpu, owned] = await Promise.all([installedGamesPromise, invoke("list_persistent_priorities"), invoke("list_gpu_preferences"), invoke("list_game_originals")]);
  const overrides = gamePathOverrides();
  return games.map((g) => {
    const savedPath = overrides[gamePathKey(g)];
    const path = typeof savedPath === "string" && savedPath ? savedPath : g.path;
    const exe = path.split(/[\\/]/).pop() || g.exe;
    return { ...g, detectedPath: g.path, detectedExe: g.exe, path, exe, managed: owned.includes("gpu|" + path.toLowerCase()) || owned.includes("priority|" + exe.toLowerCase()), priority: priorities.some((x) => x.toLowerCase() === exe.toLowerCase()), gpu: gpu.some((x) => x.toLowerCase() === path.toLowerCase()) };
  });
}
