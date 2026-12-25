// The quick WebView owns the session. No database writes.
export type PlayerDraft = { name: string; text: string; confirmed?: string; updatedAt?: number };

export function searchTerms(query: string) {
  return query.toLowerCase().split(/[,，、]/).map(s => s.trim()).filter(Boolean);
}

export function playerMatches(players: PlayerDraft[], query: string) {
  const terms = searchTerms(query);
  if (!terms.length) return players;
  const exact: PlayerDraft[] = [], prefix: PlayerDraft[] = [], other: PlayerDraft[] = [];
  for (const player of players) {
    const name = player.name.toLowerCase();
    if (terms.includes(name)) exact.push(player);
    else if (terms.some(term => name.startsWith(term))) prefix.push(player);
    else if (terms.some(term => name.includes(term))) other.push(player);
  }
  return [...exact, ...prefix, ...other];
}

export function updateDraft(players: PlayerDraft[], draft: PlayerDraft) {
  return [draft, ...players.filter(player => player.name !== draft.name)];
}

export type PlayerAction = "Rename" | "Clear Note" | "Delete Player";

export function changePlayer(players: PlayerDraft[], pins: string[], name: string,
  action: PlayerAction, replacement = "") {
  const next = replacement.trim();
  if (action === "Delete Player") {
    return { players: players.filter(p => p.name !== name), pins: pins.filter(n => n !== name) };
  }
  if (action === "Clear Note") {
    return { players: players.map(p => p.name === name ? { name, text: "" } : p), pins };
  }
  if (!next || next.length > 80 || /[,，、]/.test(next)) throw new Error("Enter one name.");
  if (players.some(p => p.name !== name && p.name.toLowerCase() === next.toLowerCase())) {
    throw new Error("Name already in use.");
  }
  return {
    players: players.map(p => p.name === name ? { ...p, name: next } : p),
    pins: pins.map(n => n === name ? next : n),
  };
}
