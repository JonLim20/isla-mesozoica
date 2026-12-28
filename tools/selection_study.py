#!/usr/bin/env python3
"""Who gets to reproduce? Reads registers of lives (ISLA_LIVES=<file> ... --soak <days>, see src/lives.rs).

    python3 tools/selection_study.py out_dir run1.csv run2.csv ...      (STUDY_DAYS=<n>: use only the first n days)

Writes tables (csv) and results.json into out_dir. Needs numpy and pandas.

- Success: hatchlings an animal has in its whole life. Only animals hatched on the island early enough for the
  longest natural life of their species to fit before the end of the run are counted (no cut-off lives).
- Selection gradients: relative success regressed on all traits at once, traits in standard deviations within
  species and run. 'brood' compares only siblings of one clutch, whose traits differ by the inheritance dice alone.
- Looks (hue, tail...) are inherited but do nothing in the simulation: they are the yardstick for chance.
- Evolution: the traits of late hatchlings against 'gene drops': the same family tree with the inheritance dice
  thrown again, which says where the traits would be by descent, mutation, newcomers and luck alone.
"""
import json, os, re, sys
from pathlib import Path
import numpy as np, pandas as pd

ROOT = Path(__file__).resolve().parent.parent
src = (ROOT / "src/species.rs").read_text()
NAMES = re.findall(r'id: "\w+", name: "([^"]+)"', src)
DIET = re.findall(r'diet: Diet::(\w+)', src)
AGES = [tuple(map(float, m)) for m in re.findall(r'breed_min_age: ([\d.]+), breed_max_age: ([\d.]+), lifespan: ([\d.]+)', src)]
assert len(NAMES) == len(AGES) == len(DIET)
GROWN = [a[0] * 2.4 * 3.5 for a in AGES]                 # LIFE_SCALE x CHILDHOOD
LONGEST = [a[2] * 2.4 * 3.0 * 1.15 + 1200 for a in AGES]  # LIFE_SCALE x LIFESPAN_BOOST, Hardiness 10, and some
DAY = 1800.0
# the chance of a gifted hatchling (GIFTED in src/sim.rs); STUDY_GIFTED=0 for registers from before it (28 Dec 2026)
GIFTED = float(os.environ.get("STUDY_GIFTED", 1 / 3))
# the species' bonuses (species_bonus in src/sim.rs), added to a hatchling's fresh rolls; STUDY_BONUS=0 for registers
# from before that (28 Dec 2026), when only the first animals and newcomers had them
_consts = {k: int(v) for k, v in re.findall(r"pub const (\w+): usize = (\d+);", src)}
BONUS = np.zeros((len(NAMES), 9))
_sim = (ROOT / "src/sim.rs").read_text()
if os.environ.get("STUDY_BONUS") != "0":
    for k, v in re.findall(r"^        ([A-Z]+) => \[([\d., ]+)\],", _sim[_sim.index("pub fn species_bonus"):].split("\n}\n")[0], re.M):
        BONUS[_consts[k], :6] = [float(x) for x in v.split(",")]
STATS = ["Hardiness", "Strength", "Agility", "Intelligence", "Aggression", "Alertness"]
TEMPER = ["Curiosity", "Sociability", "Nerve"]
LOOKS = ["hue", "light", "tail", "head", "neck", "crest"]
TRAITS = STATS + TEMPER
BCOLS = ["t", "id", "sp", "how", "nest", "male", "age0", "gen", "scale"] + TRAITS + LOOKS + ["x", "y"]


def load(path):
    rows = {k: [] for k in "BCDSE"}
    lines = open(path).read().split("\n")[:-1]             # (what follows the last line end is cut off, or empty)
    for line in lines:
        k, rest = line.split(",", 1)
        rows[k].append(rest.split(","))
    b = pd.DataFrame(rows["B"], columns=BCOLS)
    for c in BCOLS:
        if c != "how":
            b[c] = pd.to_numeric(b[c])
    c = pd.DataFrame(rows["C"], columns=["t", "nest", "sp", "mother", "father", "eggs", "mage", "fage"]).apply(pd.to_numeric)
    d = pd.DataFrame(rows["D"], columns=["t", "id", "sp", "age", "growth", "cause"])
    for k in ["t", "id", "sp", "age", "growth"]:
        d[k] = pd.to_numeric(d[k])
    s = pd.DataFrame(rows["S"], columns=["t", "id", "sp", "male", "season", "rested", "fed", "room"]).apply(pd.to_numeric)
    end = float(rows["E"][0][0]) if rows["E"] else max(b.t.max(), d.t.max())
    if "STUDY_DAYS" in os.environ:
        cut = float(os.environ["STUDY_DAYS"]) * DAY
        assert end >= cut - 60, f"{path} is only {end / DAY:.1f} days long"
        end = min(end, cut)
        b, c, d, s = (v[v.t <= end].copy() for v in (b, c, d, s))
    b = b.merge(d[["id", "age", "cause"]].rename(columns={"age": "died"}), on="id", how="left")
    b["seen"] = b.died.fillna(b.age0 + end - b.t)   # age at death, or at the end
    b["grown"] = b.seen >= b.sp.map(dict(enumerate(GROWN)))
    b = b.merge(c[["nest", "mother", "father"]], on="nest", how="left")
    clutches = pd.concat([c.mother, c.father]).value_counts()
    young = pd.concat([b.mother.dropna(), b.father.dropna()]).value_counts()
    g = b[b.grown]
    recruits = pd.concat([g.mother.dropna(), g.father.dropna()]).value_counts()
    for n, v in (("clutches", clutches), ("young", young), ("recruits", recruits)):
        b[n] = b.id.map(v).fillna(0)
    b["whole"] = (b.how == "H") & (b.t <= end - b.sp.map(dict(enumerate(LONGEST))))
    return b, c, d, s, end


def z(df, cols, by):
    g = df.groupby(by)[cols]
    sd = g.transform("std")
    return ((df[cols] - g.transform("mean")) / sd.where(sd > 1e-9)).fillna(0.0)


def ols(X, y):
    return np.linalg.lstsq(X, y, rcond=None)[0]


def gene_drop(b, reps, rng):
    """Every hatchling's traits thrown again down the real family tree. Returns ids -> (traits, reps)."""
    nt = len(TRAITS) + 1                                  # and hue, a look, as a check
    first = b[TRAITS + ["hue"]].to_numpy()
    out = np.empty((len(b), nt, reps), dtype=np.float32)
    at = {i: k for k, i in enumerate(b.id)}
    mo, fa = b.mother.to_numpy(), b.father.to_numpy()
    n = len(TRAITS)
    bonus = BONUS[b.sp.to_numpy()]
    for k in range(len(b)):
        if np.isnan(mo[k]):
            out[k] = first[k][:, None]
            continue
        m, f = out[at[mo[k]]], out[at[fa[k]]]
        p = rng.random((n, reps))
        base = np.where(p < 0.5, m[:n], np.where(p < 0.75, f[:n], (m[:n] + f[:n]) / 2))
        kept = rng.random((n, reps)) < 0.65
        fresh_roll = np.clip(np.round(rng.normal(5.5, 1.7, (n, reps))), 1, 10) + bonus[k][:, None]
        v = np.where(kept, base + rng.normal(0, 0.7, (n, reps)), fresh_roll)
        out[k, :n] = np.clip(np.round(v), 1, 10)
        lucky = np.nonzero(rng.random(reps) < GIFTED)[0]
        which = rng.integers(0, 6, len(lucky))
        out[k, which, lucky] = np.maximum(out[k, which, lucky], rng.choice([8, 9, 10], len(lucky), p=[0.6, 0.3, 0.1]))
        fresh = np.clip(rng.normal(0, 0.05, reps), -0.12, 0.12)
        out[k, n] = np.where(rng.random(reps) < 0.7, np.where(rng.random(reps) < 0.5, m[n], f[n]), fresh)
    return out


def mean_se(v):
    v = np.asarray([x for x in v if np.isfinite(x)], float)
    return float(v.mean()), float(v.std(ddof=1) / np.sqrt(len(v))) if len(v) > 1 else float("nan"), len(v)


def main():
    out = Path(sys.argv[1]); out.mkdir(parents=True, exist_ok=True)
    reps = 100
    runs = []; S = []; evo = []; res = {}
    for r, p in enumerate(sys.argv[2:]):
        b, c, d, s, end = load(p)
        b["run"] = r; s["run"] = r
        # --- evolution: late hatchlings (last quarter) against gene drops
        b = b.sort_values("t", kind="stable").reset_index(drop=True)
        drop = gene_drop(b, reps, np.random.default_rng(r))
        late = (b.how == "H") & (b.t > end * 0.75)
        for sp in range(len(NAMES)):
            m = (late & (b.sp == sp)).to_numpy()
            if m.sum() < 30:
                continue
            nul = drop[m].mean(axis=0)
            start = b[(b.how == "F") & (b.sp == sp)]
            for k, t in enumerate(TRAITS + ["hue"]):
                evo.append(dict(run=r, sp=sp, trait=t, n=int(m.sum()), gens=float(b.gen[m].mean()), start=start[t].mean(), late=b[t][m].mean(),
                                null=nul[k].mean(), null_sd=nul[k].std(ddof=1), washed=int(((b.how == "W") & (b.sp == sp)).sum())))
        runs.append(b); S.append(s)
        print(p, "births", len(b), "end day", end / DAY, "whole lives", int(b.whole.sum()), flush=True)
    b = pd.concat(runs, ignore_index=True); s = pd.concat(S, ignore_index=True); evo = pd.DataFrame(evo)
    w = b[b.whole].copy()
    res["runs"] = len(runs); res["hatched"] = int((b.how == "H").sum()); res["whole"] = len(w)
    res["generation_max"] = {str(r): int(x.gen.max()) for r, x in enumerate(runs)}
    res["still_alive_in_cohort"] = int(w.died.isna().sum())

    # --- 1. how unequal is it?
    rows = []
    for sp, g in w.groupby("sp"):
        a = g[g.grown]
        top = np.sort(g.young.to_numpy())[::-1]
        def I(v): return v.var() / v.mean() ** 2 if v.mean() > 0 else np.nan
        rows.append(dict(species=NAMES[sp], diet=DIET[sp], hatched=len(g), grew_up=g.grown.mean(), bred=(g.young > 0).mean(), bred_of_grown=(a.young > 0).mean(),
                         mean_young=g.young.mean(), top10_share=top[: max(1, len(top) // 10)].sum() / max(top.sum(), 1), most=top[0], I_all=I(g.young), I_grown=I(a.young),
                         I_males=I(a.young[a.male == 1]), I_females=I(a.young[a.male == 0]),
                         recruit_top10=np.sort(g.recruits.to_numpy())[::-1][: max(1, len(g) // 10)].sum() / max(g.recruits.sum(), 1)))
    skew = pd.DataFrame(rows); skew.to_csv(out / "skew.csv", index=False)
    tot = np.sort(w.young.to_numpy())[::-1]
    res["overall"] = dict(grew_up=w.grown.mean(), bred=(w.young > 0).mean(), bred_of_grown=(w[w.grown].young > 0).mean(), top10_share=tot[: len(tot) // 10].sum() / tot.sum(),
                          male_bred=(w[w.grown & (w.male == 1)].young > 0).mean(), female_bred=(w[w.grown & (w.male == 0)].young > 0).mean())
    # what the lives end of, for those that never grew up / never bred / bred
    w["fate"] = np.where(~w.grown, "died young", np.where(w.young > 0, "bred", "grew up, never bred"))
    pd.crosstab(w.cause.fillna("alive"), w.fate).to_csv(out / "causes.csv")
    # share of the variance in success that is settled by growing up at all (within species and run)
    dev = lambda v: v - v.groupby([w.sp, w.run]).transform("mean")
    rel = w.young / w.groupby(["sp", "run"]).young.transform("mean").replace(0, np.nan)
    w["w"] = rel
    w = w[w.w.notna()].copy()
    # keep groups big enough
    w = w[w.groupby(["sp", "run"]).id.transform("size") >= 40].copy()
    res["analysed"] = len(w)

    # --- 2. do traits explain it?
    preds = TRAITS + ["scale"] + LOOKS
    label = {"scale": "Body size (not inherited)"}
    Z = z(w, preds, [w.sp, w.run])
    w["surv"] = w.grown.astype(float)
    w["rsurv"] = w.surv / w.groupby(["sp", "run"]).surv.transform("mean")
    A = w[w.grown].copy()
    A["wa"] = A.young / A.groupby(["sp", "run"]).young.transform("mean").replace(0, np.nan)
    A = A[A.wa.notna()]
    ZA = z(A, preds, [A.sp, A.run])

    def centred(df, y, by): return (df[y] - df.groupby(by)[y].transform("mean")).to_numpy()
    grad = {}
    for name, df, zz, y in (("lifetime", w, Z, "w"), ("growing_up", w, Z, "rsurv"), ("as_adult", A, ZA, "wa")):
        yy = centred(df, y, ["sp", "run"])
        per = np.array([ols(zz[(df.run == r).to_numpy()].to_numpy(), yy[(df.run == r).to_numpy()]) for r in sorted(df.run.unique())])
        grad[name] = {p: mean_se(per[:, k]) for k, p in enumerate(preds)}
        full = ols(zz.to_numpy(), yy)
        nt = len(TRAITS) + 1
        r2 = lambda cols: 1 - ((yy - zz.to_numpy()[:, cols] @ ols(zz.to_numpy()[:, cols], yy)) ** 2).sum() / (yy ** 2).sum()
        res.setdefault("r2", {})[name] = dict(traits=float(r2(list(range(len(TRAITS))))), looks=float(r2(list(range(nt, len(preds))))))
    # siblings only
    by = ["run", "nest"]
    keep = w.groupby(by).id.transform("size") >= 2
    q = w[keep]; zq = Z[keep]
    X = (zq - zq.groupby([q.run, q.nest]).transform("mean")).to_numpy(); yy = centred(q, "w", by)
    per = np.array([ols(X[(q.run == r).to_numpy()], yy[(q.run == r).to_numpy()]) for r in sorted(q.run.unique())])
    grad["siblings"] = {p: mean_se(per[:, k]) for k, p in enumerate(preds)}
    # the middle against the ends
    Q = np.hstack([Z.to_numpy(), Z.to_numpy() ** 2 - 1]); yy = centred(w, "w", ["sp", "run"])
    per = np.array([ols(Q[(w.run == r).to_numpy()], yy[(w.run == r).to_numpy()]) for r in sorted(w.run.unique())])
    grad["curvature_x2"] = {p: mean_se(2 * per[:, len(preds) + k]) for k, p in enumerate(preds)}
    res["gradients"] = grad
    # per species
    rows = []
    for sp, g in w.groupby("sp"):
        zz = Z.loc[g.index]; yy = centred(g, "w", ["sp", "run"])
        X = zz.to_numpy(); beta = ols(X, yy); e = yy - X @ beta
        # clutch-clustered standard errors
        cl = (g.run * 10_000_000 + g.nest).to_numpy(); inv = np.linalg.pinv(X.T @ X)
        u = pd.DataFrame(X * e[:, None]).groupby(cl).sum().to_numpy()
        se = np.sqrt(np.diag(inv @ (u.T @ u) @ inv))
        for k, p in enumerate(preds):
            rows.append(dict(species=NAMES[sp], diet=DIET[sp], n=len(g), trait=p, beta=beta[k], se=se[k], t=beta[k] / se[k]))
    persp = pd.DataFrame(rows); persp.to_csv(out / "per_species.csv", index=False)
    # quarters of each trait: plain numbers
    rows = []
    for p in TRAITS + ["scale"] + LOOKS:
        lo, hi = Z[p] <= -0.8, Z[p] >= 0.8
        for n, m in (("low", lo), ("middle", ~lo & ~hi), ("high", hi)):
            rows.append(dict(trait=p, band=n, n=int(m.sum()), grew_up=w.surv[m].mean(), bred=(w.young[m] > 0).mean(), success=w.w[m].mean()))
    pd.DataFrame(rows).to_csv(out / "bands.csv", index=False)
    # best and worst tenth by the trait score, scored with the other runs' gradients
    score = np.zeros(len(w))
    for r in sorted(w.run.unique()):
        for sp in w.sp.unique():
            tr = ((w.run != r) & (w.sp == sp)).to_numpy(); te = ((w.run == r) & (w.sp == sp)).to_numpy()
            if te.sum() and tr.sum() > 100:
                cols = Z[TRAITS].to_numpy(); bt = ols(cols[tr], centred(w, "w", ["sp", "run"])[tr]); score[te] = cols[te] @ bt
    w["score"] = score; rk = w.groupby(["sp", "run"]).score.rank(pct=True)
    w["tenth"] = np.ceil(rk * 10).clip(1, 10).astype(int)
    dec = w.groupby("tenth").agg(success=("w", "mean"), bred=("young", lambda v: (v > 0).mean()), grew_up=("surv", "mean"), n=("w", "size")); dec.to_csv(out / "tenths.csv")
    yy = centred(w, "w", ["sp", "run"]); res["score_r2_out_of_run"] = float(np.corrcoef(w.score, yy)[0, 1] ** 2)

    # --- circumstances against traits: how much of the variance each settles (out of the same total)
    def R2(groups):
        g = [w[k] for k in groups]; m = w.w.groupby(g).transform("mean"); n = w.groupby(groups).ngroups
        ss = ((w.w - w.groupby(["sp", "run"]).w.transform("mean")) ** 2).sum()
        e = ((w.w - m) ** 2).sum(); base = w.groupby(["sp", "run"]).ngroups
        return float(1 - (e / (len(w) - n)) / (ss / (len(w) - base)))       # adjusted for the number of groups
    w["halfday"] = (w.t // (DAY / 2)).astype(int)
    res["variance"] = dict(grew_up_or_not=R2(["sp", "run", "grown"]), clutch=R2(["sp", "run", "nest"]), halfday_hatched=R2(["sp", "run", "halfday"]), sex=R2(["sp", "run", "male"]))
    a2 = w[w.grown]; yy = centred(a2, "w", ["sp", "run"]); lx = z(a2.assign(life=a2.seen), ["life"], [a2.sp, a2.run]).life
    res["adult_success_vs_lifespan_r2"] = float(np.corrcoef(yy, lx)[0, 1] ** 2)
    # is success itself passed on?
    P = w.set_index(["run", "id"]).w
    k = w.dropna(subset=["mother"])
    mw = P.reindex(pd.MultiIndex.from_arrays([k.run, k.mother])).to_numpy(); fw = P.reindex(pd.MultiIndex.from_arrays([k.run, k.father])).to_numpy()
    ok = np.isfinite(mw) & np.isfinite(fw)
    res["parent_child_success_r"] = dict(r=float(np.corrcoef((mw + fw)[ok], k.w.to_numpy()[ok])[0, 1]), n=int(ok.sum()))

    # --- 3. evolution
    evo["shift"] = evo.late - evo.null; evo["z"] = evo["shift"] / evo.null_sd
    evo["species"] = evo.sp.map(dict(enumerate(NAMES))); evo.to_csv(out / "evolution.csv", index=False)
    res["evolution"] = {t: dict(shift=mean_se(g.groupby("run")["shift"].mean()), z_mean=float(g.z.mean()), beyond2=float((g.z.abs() > 2).mean()), n=len(g), start=float(g.start.mean()), late=float(g.late.mean()), null=float(g.null.mean())) for t, g in evo.groupby("trait")}
    e = evo.groupby(["species", "trait"]).agg(start=("start", "mean"), late=("late", "mean"), null=("null", "mean"), shift=("shift", "mean"), sd=("shift", "std"), runs=("run", "size"), gens=("gens", "mean"), washed=("washed", "mean")).reset_index()
    e["t"] = e["shift"] / (e.sd / np.sqrt(e.runs)); e.to_csv(out / "evolution_species.csv", index=False)

    # --- 4. what stands between a grown animal and breeding, hour by hour
    s["all"] = s.season & s.rested & s.fed & s.room
    s["season_rested"] = s.season & s.rested
    gate = s.groupby("sp")[["season", "rested", "fed", "room", "all"]].mean()
    s2 = s[(s.season == 1) & (s.rested == 1)]
    gate["fed_when_due"] = s2.groupby("sp").fed.mean(); gate["room_when_due"] = s2.groupby("sp").room.mean()
    gate.index = [NAMES[i] for i in gate.index]; gate.to_csv(out / "gates.csv")
    res["gates"] = {k: float(v) for k, v in s[["season", "rested", "fed", "room", "all"]].mean().items()}
    res["gates_when_due"] = dict(fed=float(s2.fed.mean()), room=float(s2.room.mean()))
    # --- 5. how a trait works: grown animals' lifespan, clutches a day of grown life, ends, and the four needs, by band
    A["days"] = (A.seen - A.sp.map(dict(enumerate(GROWN)))).clip(lower=60) / DAY
    A["rate"] = A.clutches / A.days
    for k in ("days", "rate"):
        A["r" + k] = A[k] / A.groupby(["sp", "run"])[k].transform("mean")
    res["how"] = {}
    for y in ("rdays", "rrate"):
        yy = centred(A, y, ["sp", "run"])
        per = np.array([ols(ZA[(A.run == r).to_numpy()].to_numpy(), yy[(A.run == r).to_numpy()]) for r in sorted(A.run.unique())])
        res["how"][y] = {p: mean_se(per[:, k]) for k, p in enumerate(preds)}
    rows = []
    kind = A.cause.fillna("alive").map(lambda c: c if c in ("old age", "predation", "a fight to the death", "killed by its prey", "wounds", "starvation", "thirst") else "other")
    bands = {}
    for p in TRAITS:
        band = pd.Series(np.where(ZA[p] <= -0.8, "low", np.where(ZA[p] >= 0.8, "high", "middle")), index=A.index); bands[p] = band
        for n, g in A.groupby(band):
            row = dict(trait=p, band=n, n=len(g), success=g.wa.mean(), days=g.rdays.mean(), rate=g.rrate.mean())
            row.update({c: (kind[g.index] == c).mean() for c in sorted(kind.unique())}); rows.append(row)
    pd.DataFrame(rows).to_csv(out / "how.csv", index=False)
    rows = []
    for p in TRAITS:
        m = s.merge(A[["run", "id"]].assign(band=bands[p]), on=["run", "id"])
        # (species in equal measure in every band)
        x = m.groupby(["sp", "band"])[["rested", "fed", "room", "all"]].mean().groupby("band").mean()
        for n, g in x.iterrows():
            rows.append(dict(trait=p, band=n, **g.to_dict()))
    pd.DataFrame(rows).to_csv(out / "gates_by_trait.csv", index=False)
    json.dump(res, open(out / "results.json", "w"), indent=1, default=float)
    w.drop(columns=["x", "y"]).to_csv(out / "whole_lives.csv", index=False)
    print(json.dumps(res, indent=1, default=float))


main()
