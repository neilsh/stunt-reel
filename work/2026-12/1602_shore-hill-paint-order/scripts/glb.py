"""Read a binary glTF's JSON and accessors (export-gltf output); for #1602's probes."""
import json, struct, numpy as np
def load(path):
    b=open(path,'rb').read()
    jl=struct.unpack_from('<I',b,12)[0]; j=json.loads(b[20:20+jl]); off=20+jl
    bl=struct.unpack_from('<I',b,off)[0]; bin_=b[off+8:off+8+bl]
    return j, bin_
def acc(j,bin_,i):
    a=j['accessors'][i]; bv=j['bufferViews'][a['bufferView']]
    n={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4,'MAT4':16}[a['type']]
    dt={5126:np.float32,5125:np.uint32,5123:np.uint16,5121:np.uint8}[a['componentType']]
    o=bv.get('byteOffset',0)+a.get('byteOffset',0)
    arr=np.frombuffer(bin_,dtype=dt,count=a['count']*n,offset=o)
    return arr.reshape(a['count'],n) if n>1 else arr
