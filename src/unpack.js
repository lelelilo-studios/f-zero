// Runs in a worker: unpacks one mesh, so that the picture never waits for it.
import { decode, inflate } from './meshpack.js';
onmessage = async e => { const { id, m, b } = e.data; try { const d = decode(m, await inflate(b, 0, b.byteLength)); postMessage({ id, d }, [d.pos.buffer, d.nor.buffer, d.col.buffer, d.idx.buffer]); } catch (x) { postMessage({ id, x: String(x) }); } };
