# Cuts Dr. Lim's sheet of the spy coming down by parachute and lying dead (assets/sprites/source/spy_fall_parts.png).
#   python3 tools/fall_frames.py [a folder for a picture to look at]
# Writes assets/sprites/spy_fall.png, at 0.3 of the sheet's size (about what the screen shows), in cells of 82 x 116:
#   above: hanging under the parachute, steering it, touching down, out of the harness; his feet at (41, 113)
#   below: dead face down, on his side, face up, in the middle of the cell; and the parachute alone, from the sheet's small drawing.
# (The fourth of the dead, tangled in the parachute, is left out: Jon, 30 Dec 2026.)
import sys
import numpy as np
from PIL import Image

S = np.array(Image.open('assets/sprites/source/spy_fall_parts.png').convert('RGBA'))
S[S[..., 3] < 24] = 0          # (the soft halo round the drawings)
S = Image.fromarray(S)
CW, CH, K = 82, 116, 0.3
out = Image.new('RGBA', (CW * 4, CH * 2))


def small(box):
    # (shrunk with its colours weighed by how solid they are, or the edges go pale)
    a = np.array(S.crop(box)).astype(np.float32) / 255
    a[..., :3] *= a[..., 3:]
    w, h = round((box[2] - box[0]) * K), round((box[3] - box[1]) * K)
    k = np.stack([np.array(Image.fromarray(a[..., c]).resize((w, h), Image.Resampling.LANCZOS)) for c in range(4)], -1)
    k[..., :3] /= np.maximum(k[..., 3:], 1e-2)
    return Image.fromarray((k.clip(0, 1) * 255).round().astype(np.uint8))


# (box on the sheet, and where his feet are)
for c, (box, foot) in enumerate([((26, 120, 256, 492), (140, 486)), ((276, 126, 510, 492), (420, 486)), ((528, 184, 738, 484), (642, 478)), ((776, 268, 998, 490), (872, 484))]):
    out.paste(small(box), (c * CW + 41 - round((foot[0] - box[0]) * K), 113 - round((foot[1] - box[1]) * K)))
for c, box in enumerate([(30, 690, 256, 890), (288, 690, 494, 892), (526, 694, 746, 896)]):
    k = small(box)
    out.paste(k, (c * CW + (CW - k.width) // 2, CH + (CH - k.height) // 2))
k = S.crop((940, 580, 992, 616))
out.paste(k, (3 * CW + (CW - k.width) // 2, CH + (CH - k.height) // 2))
out.save('assets/sprites/spy_fall.png', optimize=True)
if len(sys.argv) > 1:
    look = Image.new('RGBA', out.size, (112, 138, 84, 255))
    look.alpha_composite(out)
    look.convert('RGB').resize((out.width * 3, out.height * 3)).save(sys.argv[1].rstrip('/') + '/spy-fall.png')
