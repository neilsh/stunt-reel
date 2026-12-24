from pathlib import Path
from stunt_reel.parity_probe import make_strip
ref = Path('/home/user/stunt-reel.data/captures/vault-location/frames')
make_strip(ref, [Path('/tmp/claude-0/store-snapped'), Path('/tmp/claude-0/store-unsnapped')], 588, 6535, (0, 0, 320, 185), 1,
           Path('work/2026-12/1488_modern-unsnapped/images/location-6535-capture-snapped-unsnapped.png'))
