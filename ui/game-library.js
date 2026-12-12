"use strict";
let installedGamesPromise;
async function installedGames(refresh = false) {
  if (refresh) installedGamesPromise = null;
  if (!installedGamesPromise) installedGamesPromise = invoke("list_installed_games").catch((e) => { installedGamesPromise = null; throw e; });
  const [games, priorities, gpu, owned] = await Promise.all([installedGamesPromise, invoke("list_persistent_priorities"), invoke("list_gpu_preferences"), invoke("list_game_originals")]);
  return games.map((g) => ({ ...g, managed: owned.includes("gpu|" + g.path.toLowerCase()) || owned.includes("priority|" + g.exe.toLowerCase()), priority: priorities.some((x) => x.toLowerCase() === g.exe.toLowerCase()), gpu: gpu.some((x) => x.toLowerCase() === g.path.toLowerCase()) }));
}
