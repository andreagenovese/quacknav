"""judge.py <stands.json>... [--feat a,b,c]: can a small learned judge say "the peak is the duck's place" sooner than the fixed bars, in a room it never saw?

Leave one house out: trained on the stands of the other houses, asked on the
held-out one. The label: the peak within 0.20 m of the truth. The judge's bar
is the strictest that accepts no wrong peak on training episodes it did not
see (5 folds by episode). Per held-out house: AUC per stand, and per episode
(a loss to the next verdict or the trial's end) the first stand accepted —
right, a little off (0.20–0.30 m) or wrong (further) — against the filter's
own verdict.
"""
import json, sys
import numpy as np
from sklearn.linear_model import LogisticRegression
from sklearn.ensemble import GradientBoostingClassifier
from sklearn.pipeline import make_pipeline
from sklearn.preprocessing import StandardScaler
from sklearn.metrics import roc_auc_score
from sklearn.model_selection import GroupKFold, cross_val_predict

args = sys.argv[1:]
F = ["n", "travel", "points", "mass", "fit", "jump", "mass_prev", "fit_prev"]
if "--feat" in args:
    F = args[args.index("--feat") + 1].split(","); del args[args.index("--feat"):args.index("--feat") + 2]
R = []
for f in args:
    for r in json.load(open(f)):
        r["points"] = r.get("joined", r["points"])
        if r["fit"] is not None and all(r.get(k) is not None for k in F): R.append(r)
ep, last = 0, None
for r in R:
    key = (r["house"], r["round"], r["arm"], r["kind"], r["k"])
    if key != last or r["n"] <= 1: ep += 1
    last = key; r["ep"] = ep
X = np.array([[r[k] for k in F] for r in R], float); y = np.array([r["err"] < 0.20 for r in R]); H = np.array([r["house"] for r in R]); E = np.array([r["ep"] for r in R])
print(f"{len(R)} judged stands, {y.sum()} right, {(~y).sum()} wrong, {ep} episodes; features {F}")

def first(rows, accept):
    out = {}
    for r, a in zip(rows, accept):
        if a and r["ep"] not in out: out[r["ep"]] = (r["n"], r["err"])
    return out

MODELS = (("logistic", lambda: make_pipeline(StandardScaler(), LogisticRegression(max_iter=3000))),
          ("boosted trees", lambda: GradientBoostingClassifier(n_estimators=120, max_depth=2, subsample=0.8, random_state=0)))
for h in sorted(set(H)):
    tr, te = H != h, H == h
    if tr.sum() == 0: continue
    rows = [r for r, t in zip(R, te) if t]; eps = len({r["ep"] for r in rows})
    print(f"\nheld out: {h} ({te.sum()} stands, {eps} episodes; trained on {tr.sum()} stands of {sorted(set(H[tr]))})")
    def show(name, got):
        ok = sorted(v[0] for v in got.values() if v[1] < 0.20)
        near = sum(0.20 <= v[1] < 0.30 for v in got.values()); wrong = [f"{v[1]:.2f}" for v in got.values() if v[1] >= 0.30]
        print(f"  {name:40s} right {len(ok):3d}/{eps}, a little off {near}, wrong {len(wrong)} ({' '.join(wrong)}), at stand {ok[len(ok)//2] if ok else '-'} median, {np.mean(ok) if ok else float('nan'):.1f} mean")
    real = first(rows, [r["verdict"] for r in rows]); show("the filter's own verdict", real)
    for name, make in MODELS:
        model = make()
        ptr = cross_val_predict(make(), X[tr], y[tr], groups=E[tr], cv=GroupKFold(5), method="predict_proba")[:, 1]
        model.fit(X[tr], y[tr]); pte = model.predict_proba(X[te])[:, 1]
        for what, bar in (("0 wrong where trained", ptr[~y[tr]].max() + 1e-6), ("1 % wrong where trained", np.quantile(ptr[~y[tr]], 0.99))):
            got = first(rows, pte > bar)
            show(f"{name}, AUC {roc_auc_score(y[te], pte):.2f}, {what}", got)
            both = np.array([got[e][0] - real[e][0] for e in got if e in real and got[e][1] < 0.2 and real[e][1] < 0.2])
            if len(both):
                print(f"      where both are right ({len(both)}): {both.mean():+.1f} stands against the filter (earlier in {(both<0).sum()}, later in {(both>0).sum()})")
