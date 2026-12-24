# Technical P0 placeholder; not the approved final visual design.
import struct, zlib
from pathlib import Path

def chunk(k, d):
    return struct.pack('>I', len(d)) + k + d + struct.pack('>I', zlib.crc32(k+d) & 0xffffffff)

def png(n):
    data = bytearray()
    for y in range(n):
        data.append(0)
        for x in range(n):
            border = n*0.23 < x < n*0.77 and n*0.15 < y < n*0.85
            inner = n*0.32 < x < n*0.68 and n*0.25 < y < n*0.75
            data.extend((242,245,250,255) if border and not inner else (15,24,47,255))
    return b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>2I5B',n,n,8,6,0,0,0))+chunk(b'IDAT',zlib.compress(data))+chunk(b'IEND',b'')
root = Path('src-tauri/icons')
sizes = [16,32,48,256]
images = [png(n) for n in sizes]
header = struct.pack('<3H',0,1,len(images)); offset=6+16*len(images)
for n,img in zip(sizes,images):
    header += struct.pack('<4B2H2I', n%256,n%256,0,0,1,32,len(img),offset);offset+=len(img)
(root/'icon.ico').write_bytes(header+b''.join(images))
(root/'icon.png').write_bytes(images[-1])
