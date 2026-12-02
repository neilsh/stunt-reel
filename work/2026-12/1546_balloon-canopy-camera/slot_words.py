import numpy as np, json, subprocess, sys
def qm(q):
    x,y,z,w=q
    return np.array([[1-2*(y*y+z*z),2*(x*y-w*z),2*(x*z+w*y)],[2*(x*y+w*z),1-2*(x*x+z*z),2*(y*z-w*x)],[2*(x*z-w*y),2*(y*z+w*x),1-2*(x*x+y*y)]])
for t in sys.argv[1:]:
    d=json.loads(subprocess.check_output(['target/release/stuntreel','film-slots','--flm','/home/user/stunt-reel.data/corpus/stuntisl/VAULT/BALLOON.FLM','--tick',t]))
    x,y,z,w=d['slots'][0]['quat']; M=qm([-x,-y,z,w])
    w1=np.arcsin(-M[1,2]); w0=np.arctan2(M[1,0],M[1,1]); w2=-np.arctan2(M[0,2],M[2,2])
    print(t, 'w0(roll z)=%.2f w1(pitch x)=%.2f w2(yaw y)=%.2f'%tuple(np.degrees([w0,w1,w2])))
