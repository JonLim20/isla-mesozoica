# Cuts the commando under his parachute out of Dr. Lim's sheet (31 Dec 2026), for the patrols that jump in.
#   python3 tools/cut_chute.py
# Reads assets/sprites/source/commando.png, writes assets/sprites/commando_chute.png.
import numpy as np
from PIL import Image
a = np.array(Image.open('assets/sprites/source/commando.png').convert('RGBA'))[382:578, 926:1080].astype(np.float32)
# (the halo round him goes; between the canopy and his shoulders it is mostly lines, and those stay)
least = np.full(a.shape[:2], 200.0)
least[42:92, 25:122] = 150
a[a[..., 3] < least] = 0
a[..., 3] = np.where(a[..., 3] > 0, 255, 0)
a[..., :3] = (a[..., :3] * 1.12).clip(0, 255)
ys, xs = np.nonzero(a[..., 3])
a = a[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
im = Image.fromarray(a.astype(np.uint8))
im.save('assets/sprites/commando_chute.png')
print(im.size)
