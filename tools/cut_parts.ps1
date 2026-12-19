# Cuts the person's dinosaur parts sheet (newmodelparts.png: 11 species x heads/torsos/forelimbs/
# hindlimbs/tails x 4 variations, on white) into a small transparent atlas for the game, plus an index.
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File tools\cut_parts.ps1 <sheet.png> <out.png> <out.txt>
param([string]$Sheet, [string]$OutPng, [string]$OutTxt, [switch]$DarkBackground, [int]$Shrink = 4, [string]$RowsP = "100,180,255,330,405,480,557,633,710,787,862", [double]$Y0P = 62, [int]$RowBase = 0)

Add-Type -AssemblyName System.Drawing
Add-Type -ReferencedAssemblies System.Drawing -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;

public static class PartCutter {
    public static string Run(string sheet, string outPng, string outTxt, bool darkBg, int shrink, double[] rowsP, double y0P, int rowBase) {
        var src = new Bitmap(sheet);
        int W = src.Width, H = src.Height;
        var data = src.LockBits(new Rectangle(0, 0, W, H), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
        int[] px = new int[W * H];
        Marshal.Copy(data.Scan0, px, 0, px.Length);
        src.UnlockBits(data);
        src.Dispose();
        double sx = W / 1600.0, sy = H / 900.0;
        // white (or nearly) background candidates
        bool[] cand = new bool[W * H];
        int bgc = px[0]; int br0 = (bgc >> 16) & 255, bg0 = (bgc >> 8) & 255, bb0 = bgc & 255;
        for (int i = 0; i < px.Length; i++) {
            if (darkBg) {
                int q = px[i]; int qr = (q >> 16) & 255, qg = (q >> 8) & 255, qb = q & 255;
                cand[i] = Math.Abs(qr - br0) <= 22 && Math.Abs(qg - bg0) <= 22 && Math.Abs(qb - bb0) <= 22;
                continue;
            }
            int p = px[i];
            int a = (p >> 24) & 255, r = (p >> 16) & 255, g = (p >> 8) & 255, b = p & 255;
            int mn = Math.Min(r, Math.Min(g, b)), mx = Math.Max(r, Math.Max(g, b));
            cand[i] = a < 40 || (mn >= 218 && mx - mn <= 28);
        }
        // background = candidates connected to the border
        bool[] bg = new bool[W * H];
        var st = new Stack<int>();
        for (int x = 0; x < W; x++) { st.Push(x); st.Push((H - 1) * W + x); }
        for (int y = 0; y < H; y++) { st.Push(y * W); st.Push(y * W + W - 1); }
        while (st.Count > 0) {
            int i = st.Pop();
            if (bg[i] || !cand[i]) continue;
            bg[i] = true;
            int x = i % W, y = i / W;
            if (x > 0) st.Push(i - 1);
            if (x < W - 1) st.Push(i + 1);
            if (y > 0) st.Push(i - W);
            if (y < H - 1) st.Push(i + W);
        }
        // grid of part centres (measured on a 1600x900 preview)
        double[] colsP = { 263, 315, 366, 417, 512, 583, 655, 727, 820, 872, 925, 978, 1072, 1127, 1183, 1240, 1336, 1404, 1472, 1543 };
        int NC = colsP.Length, NR = rowsP.Length;
        double x0 = 232 * sx, y0 = y0P * sy;
        // connected components of the foreground in the grid area
        int[] lab = new int[W * H];
        var cells = new List<int>[NR * NC];
        for (int k = 0; k < cells.Length; k++) cells[k] = new List<int>();
        var compPix = new List<List<int>>();
        compPix.Add(null);
        int dropped = 0;
        for (int start = 0; start < px.Length; start++) {
            if (bg[start] || lab[start] != 0) continue;
            int sxp = start % W, syp = start / W;
            if (sxp < x0 || syp < y0) continue;
            int id = compPix.Count;
            var pix = new List<int>();
            st.Push(start);
            lab[start] = id;
            long cx = 0, cy = 0;
            while (st.Count > 0) {
                int i = st.Pop();
                pix.Add(i);
                int x = i % W, y = i / W;
                cx += x; cy += y;
                for (int dy = -1; dy <= 1; dy++) for (int dx = -1; dx <= 1; dx++) {
                    int nx = x + dx, ny = y + dy;
                    if (nx < 0 || ny < 0 || nx >= W || ny >= H) continue;
                    int j = ny * W + nx;
                    if (!bg[j] && lab[j] == 0) { lab[j] = id; st.Push(j); }
                }
            }
            compPix.Add(pix);
            if (pix.Count < 60 / (shrink * shrink / 16 + 1) + 6) { dropped++; continue; }
            double mx = (double)cx / pix.Count / sx, my = (double)cy / pix.Count / sy;
            int bc = -1, br = -1; double bd = 1e9;
            for (int c = 0; c < NC; c++) for (int r = 0; r < NR; r++) {
                double ddx = (mx - colsP[c]) / 26.0, ddy = (my - rowsP[r]) / 38.0;
                double d = ddx * ddx + ddy * ddy;
                if (d < bd) { bd = d; bc = c; br = r; }
            }
            if (bd > 2.2) { dropped++; continue; }
            cells[br * NC + bc].Add(id);
        }
        // cut each cell, shrink 4x (area average, alpha-weighted) and pack
        int S = shrink;
        var parts = new List<Tuple<int, int, int, int, int[], int>>(); // row, col, w, h, pixels(argb), meanRGB
        foreach (var r in new int[NR]) { }
        for (int r = 0; r < NR; r++) for (int c = 0; c < NC; c++) {
            var ids = cells[r * NC + c];
            if (ids.Count == 0) { parts.Add(Tuple.Create(r, c, 0, 0, new int[0], 0)); continue; }
            int minx = int.MaxValue, miny = int.MaxValue, maxx = 0, maxy = 0;
            var set = new HashSet<int>(ids);
            foreach (int id in ids) foreach (int i in compPix[id]) {
                int x = i % W, y = i / W;
                if (x < minx) minx = x; if (x > maxx) maxx = x; if (y < miny) miny = y; if (y > maxy) maxy = y;
            }
            int bw = (maxx - minx + 1 + S - 1) / S + 2, bh = (maxy - miny + 1 + S - 1) / S + 2;
            int[] outp = new int[bw * bh];
            double mr = 0, mg = 0, mb = 0, mw = 0;
            for (int oy = 0; oy < bh - 2; oy++) for (int ox = 0; ox < bw - 2; ox++) {
                double ar = 0, ag = 0, ab = 0, aa = 0;
                for (int ky = 0; ky < S; ky++) for (int kx = 0; kx < S; kx++) {
                    int x = minx + ox * S + kx, y = miny + oy * S + ky;
                    if (x > maxx || y > maxy) continue;
                    int i = y * W + x;
                    if (!set.Contains(lab[i])) continue;
                    int p = px[i];
                    ar += (p >> 16) & 255; ag += (p >> 8) & 255; ab += p & 255; aa += 1;
                }
                if (aa == 0) continue;
                int A = (int)Math.Round(255.0 * aa / (S * S));
                int R = (int)(ar / aa), G = (int)(ag / aa), B = (int)(ab / aa);
                outp[(oy + 1) * bw + ox + 1] = (A << 24) | (R << 16) | (G << 8) | B;
                mr += R * aa; mg += G * aa; mb += B * aa; mw += aa;
            }
            int mean = mw > 0 ? (((int)(mr / mw)) << 16) | (((int)(mg / mw)) << 8) | (int)(mb / mw) : 0;
            parts.Add(Tuple.Create(r, c, bw, bh, outp, mean));
        }
        // shelf packing
        int AW = 2048, xcur = 0, ycur = 0, shelf = 0;
        var pos = new int[parts.Count * 2];
        for (int k = 0; k < parts.Count; k++) {
            var p = parts[k];
            if (p.Item3 == 0) continue;
            if (xcur + p.Item3 > AW) { xcur = 0; ycur += shelf; shelf = 0; }
            pos[k * 2] = xcur; pos[k * 2 + 1] = ycur;
            xcur += p.Item3; shelf = Math.Max(shelf, p.Item4);
        }
        int AH = ycur + shelf;
        var atlas = new Bitmap(AW, AH, PixelFormat.Format32bppArgb);
        var ad = atlas.LockBits(new Rectangle(0, 0, AW, AH), ImageLockMode.WriteOnly, PixelFormat.Format32bppArgb);
        int[] apx = new int[AW * AH];
        var sb = new StringBuilder();
        sb.AppendLine("# row col x y w h meanRGB  (rows: species in sheet order; cols: 0-3 heads, 4-7 torsos, 8-11 forelimbs, 12-15 hindlimbs, 16-19 tails)");
        int missing = 0;
        for (int k = 0; k < parts.Count; k++) {
            var p = parts[k];
            if (p.Item3 == 0) { missing++; continue; }
            int ox = pos[k * 2], oy = pos[k * 2 + 1];
            for (int y = 0; y < p.Item4; y++) for (int x = 0; x < p.Item3; x++) apx[(oy + y) * AW + ox + x] = p.Item5[y * p.Item3 + x];
            sb.AppendLine(string.Format("{0} {1} {2} {3} {4} {5} {6:x6}", p.Item1 + rowBase, p.Item2, ox, oy, p.Item3, p.Item4, p.Item6));
        }
        Marshal.Copy(apx, 0, ad.Scan0, apx.Length);
        atlas.UnlockBits(ad);
        atlas.Save(outPng, ImageFormat.Png);
        atlas.Dispose();
        File.WriteAllText(outTxt, sb.ToString());
        return string.Format("atlas {0}x{1}, {2} parts, {3} empty cells, {4} specks dropped", AW, AH, parts.Count - missing, missing, dropped);
    }
}
'@
$rows = [double[]]($RowsP.Split(",") | ForEach-Object { [double]$_ })
[PartCutter]::Run($Sheet, $OutPng, $OutTxt, [bool]$DarkBackground, $Shrink, $rows, $Y0P, $RowBase)
