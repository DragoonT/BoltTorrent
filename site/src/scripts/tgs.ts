// The program's own animated trophies as the players read them: public/trophies/*.tgs, unpacked, each fetched once
import { base } from '../i18n/base';
const kept = new Map<string, Promise<string>>();
export async function film(id: string): Promise<unknown> {
  if (!kept.has(id)) kept.set(id, (async () => {
    const zip = await (await fetch(`${base}/trophies/${id}.tgs`)).arrayBuffer();
    const stream = new Blob([zip]).stream();
    // some hosts send .tgs already unpacked
    return new Uint8Array(zip)[0] === 0x1f ? new Response(stream.pipeThrough(new DecompressionStream('gzip'))).text() : new Response(stream).text();
  })());
  return JSON.parse(await kept.get(id)!);
}
