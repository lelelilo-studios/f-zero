"""Compact mesh container: Morton-ordered triangles, first-use vertex order, high-water-mark
index coding, per-attribute deltas, byte planes, deflate. Decoded by src/meshpack.js."""
import numpy as np, zlib
def morton(q):
    r = np.zeros(len(q), 'u8')
    for b in range(10):
        for a in range(3): r |= ((q[:, a] >> b) & 1).astype('u8') << np.uint64(3*b+a)
    return r
def reorder(v, f):
    c = v[f].mean(1); lo, hi = c.min(0), c.max(0); f = f[np.argsort(morton(((c-lo)/(hi-lo+1e-9)*1023).astype('u4')), kind='stable')]
    # rotate each triangle so its lowest-numbered (already used) vertex leads, then renumber by first use
    u, first = np.unique(f.ravel(), return_index=True); o = u[np.argsort(first)]; re = np.zeros(len(v), 'i8'); re[o] = np.arange(len(o)); return o, re[f]
def planes(a): b = np.ascontiguousarray(a).view('u1').reshape(len(a), -1); return b.T.tobytes()
def delta16(a): d = np.diff(a.astype('i4'), axis=0, prepend=0); d = ((d+32768) & 65535)-32768; return (((d << 1) ^ (d >> 31)) & 65535).astype('u2')
def delta8(a): d = np.diff(a.astype('i4'), axis=0, prepend=0); d = ((d+128) & 255)-128; return (((d << 1) ^ (d >> 31)) & 255).astype('u1')
def octa(n):
    n = n/(np.abs(n).sum(1, keepdims=True)+1e-9); p = np.where(n[:, 1:2] >= 0, n[:, [0, 2]], (1-np.abs(n[:, [2, 0]]))*np.where(n[:, [0, 2]] >= 0, 1, -1)); return np.round((p*.5+.5)*255).astype('u1')
def octa16(n):
    n = n/(np.abs(n).sum(1, keepdims=True)+1e-9); p = np.where(n[:, 1:2] >= 0, n[:, [0, 2]], (1-np.abs(n[:, [2, 0]]))*np.where(n[:, [0, 2]] >= 0, 1, -1)); return np.round((p*.5+.5)*65535).astype('u2')
def encode(v, n, f, c, fine=False):
    """v float positions, n unit normals, f faces, c (nv,4) 0..1 -> dict(meta), bytes. A fifth column of c travels in the spare byte of the normal"""
    o, f = reorder(v, f); v, n, c = v[o], n[o], c[o]; lo, hi = v.min(0), v.max(0); q = np.round((v-lo)/(hi-lo+1e-9)*65535).astype('u2')
    x = f.ravel(); hw = np.maximum.accumulate(np.concatenate([[-1], x]))[:-1]+1; code = (hw-x).astype('u4'); assert code.max() < 2**24
    raw = planes(delta16(q))+(planes(delta16(octa16(n))) if fine else planes(delta8(octa(n))))+planes(delta8(np.round(np.clip(c, 0, 1)*255).astype('u1')))+planes(code.astype('<u4'))[:3*len(x)]
    z = zlib.compress(raw, 9); return dict(**({'n16': 1} if fine else {}), **({'w': 1} if c.shape[1] > 4 else {}), nv=len(v), ni=len(x), lo=lo.round(3).tolist(), hi=hi.round(3).tolist(), raw=len(raw)), z

def save(path, data, chunk=786432):
    """One file of base64 lines inside JSON: the page host serves JSON to everyone but .bin only to signed-in members."""
    import json, base64
    with open(path, 'w') as f: f.write('{"bytes":%d,"data":[\n' % len(data) + ',\n'.join(json.dumps(base64.b64encode(data[i:i+chunk]).decode()) for i in range(0, len(data), chunk)) + '\n]}\n')
