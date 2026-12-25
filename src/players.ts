export type Observation = { id: string; text: string; createdAt: number; updatedAt: number };
export type Player = Observation & {
  name: string;
  summary: string;
  summaryDraft?: string;
  editingId?: string;
  observations: Observation[];
};

export function newPlayer(name: string): Player {
  const now = Date.now();
  return { id: crypto.randomUUID(), name, summary: "", text: "", observations: [], createdAt: now, updatedAt: now };
}

export function record(player: Player, summary: boolean): Player {
  const now = Date.now();
  if (summary) {
    if (player.summaryDraft === undefined) return player;
    return { ...player, summary: player.summaryDraft, summaryDraft: undefined, updatedAt: now };
  }
  if (!player.text.trim()) return player;
  const observations = player.editingId
    ? player.observations.map(o => o.id === player.editingId ? { ...o, text: player.text, updatedAt: now } : o)
    : [{ id: crypto.randomUUID(), text: player.text, createdAt: now, updatedAt: now }, ...player.observations];
  return { ...player, observations, text: "", editingId: undefined, updatedAt: now };
}

export function preview(player: Player) {
  return [player.summaryDraft ?? player.summary, player.text || player.observations[0]?.text].filter(Boolean).join("\n");
}

export function searchTerms(query: string) {
  return query.toLowerCase().split(/[,，、]/).map(s => s.trim()).filter(Boolean);
}

export function playerMatches(players: Player[], query: string) {
  const terms = searchTerms(query);
  if (!terms.length) return players;
  const exact: Player[] = [], prefix: Player[] = [], other: Player[] = [];
  for (const player of players) {
    const name = player.name.toLowerCase();
    if (terms.includes(name)) exact.push(player);
    else if (terms.some(term => name.startsWith(term))) prefix.push(player);
    else if (terms.some(term => name.includes(term))) other.push(player);
  }
  return [...exact, ...prefix, ...other];
}

export function updateDraft(players: Player[], draft: Player) {
  return [draft, ...players.filter(player => player.name !== draft.name)];
}

export type PlayerAction = "Rename" | "Clear Note" | "Delete Player";

export function changePlayer(players: Player[], pins: string[], name: string,
  action: PlayerAction, replacement = "") {
  const next = replacement.trim();
  if (action === "Delete Player") {
    return { players: players.filter(p => p.name !== name), pins: pins.filter(n => n !== name) };
  }
  if (action === "Clear Note") {
    return { players: players.map(p => p.name === name ? { ...p, text: "", summary: "", observations: [], editingId: undefined, summaryDraft: undefined, updatedAt: Date.now() } : p), pins };
  }
  if (!next || next.length > 80 || /[,，、]/.test(next)) throw new Error("Enter one name.");
  if (players.some(p => p.name !== name && p.name.toLowerCase() === next.toLowerCase())) {
    throw new Error("Name already in use.");
  }
  return {
    players: players.map(p => p.name === name ? { ...p, name: next, updatedAt: Date.now() } : p),
    pins: pins.map(n => n === name ? next : n),
  };
}
