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
