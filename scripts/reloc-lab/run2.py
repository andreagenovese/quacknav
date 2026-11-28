import sys, numpy as np
from multiprocessing import Pool
from core import *
import methods as M, heights as Hh, sig
def sig_prior(c, db, w=4.0, bar=0.08, top=3, sd=0.20):
    def f(o):
        L = [x for x in sig.lookup(db, o) if x[0] <= bar][:top]
        if not L: return None
        P = np.ones((c.h, c.w), np.float32)
        ys, xs = np.mgrid[:c.h, :c.w]
        for d, p in L:
            i, j = c.cell_of(p[0], p[1])
            P += w * np.exp(-((ys - i) ** 2 + (xs - j) ** 2) * c.cell ** 2 / (2 * sd * sd))
        return P
    return f
def run(name):
    c = Case(name); R = {}
    own = M.observe(c); pol = M.observe_given(c, M.pollen_stops(c)); walk = M.walking(c)
    for tag, obs in (("own views", own), ("Pollen's views", pol)):
        R[f"2  two stops | {tag}"] = M.two_stops(c, obs)
        R[f"5  delayed need 3 lead 2 | {tag}"] = M.delayed(c, obs)
        R[f"5  delayed need 4 lead 3 | {tag}"] = M.delayed(c, obs, need=4, lead=3)
        R[f"4  bayes mass .95 | {tag}"] = M.bayes2(c, obs)
        R[f"4  bayes mass .9 hold 2 | {tag}"] = M.bayes2(c, obs, mass=0.9, hold=2)
        R[f"4  bayes mass .8 | {tag}"] = M.bayes2(c, obs, mass=0.8)
        R[f"4b bayes .95 + walking | {tag}"] = M.bayes2(c, M.merged(obs, walk))
        R[f"4b bayes .9 hold 2 + walking | {tag}"] = M.bayes2(c, M.merged(obs, walk), mass=0.9, hold=2)
        R[f"4b bayes .95 + walking weak (x6) | {tag}"] = M.bayes2(c, M.merged(obs, walk), walk_scale=6.0)
        R[f"I  two AND bayes .5 | {tag}"] = M.two_and_bayes(c, obs)
        R[f"I  two (bar .04, no margin) AND bayes .5 | {tag}"] = M.two_and_bayes(c, obs, bar=0.04, margin=0.0)
        R[f"I  two (bar .05, no margin) AND bayes .7 | {tag}"] = M.two_and_bayes(c, obs, bar=0.05, margin=0.0, need_mass=0.7)
        R[f"I  two AND bayes+walking .5 | {tag}"] = M.two_and_bayes(c, M.merged(obs, walk))
        R[f"I  two OR bayes .95 | {tag}"] = M.first_of(R[f"2  two stops | {tag}"], R[f"4  bayes mass .95 | {tag}"])
    db = sig.database(c)
    R["I  bayes .95 + signature prior | own views"] = M.bayes2(c, own, prior_of=sig_prior(c, db))
    R["I  bayes .9 hold 2 + signature prior | own views"] = M.bayes2(c, own, mass=0.9, hold=2, prior_of=sig_prior(c, db))
    fields, flat, _ = Hh.layered_map(c, (0.20,)); S = Hh.layered_stops(c, (0.20,)); lay = Hh.layered_cost(fields)
    def both(w):
        def f(P, yaws):
            Q = np.unique(P[:, :2], axis=0); Ce, He = c.field.cost(Q, yaws, hits=True); Cl, _ = lay(P, yaws)
            return (Ce + w * Cl) / (1 + w), He
        return f
    for w in (0.5, 1.0):
        ob = M.observe(c, S=S, costfn=both(w))
        R[f"I  two stops on 2D + heights (w {w}) | own views"] = M.two_stops(c, ob)
        R[f"I  bayes .95 on 2D + heights (w {w}) | own views"] = M.bayes2(c, ob)
        R[f"I  bayes .9 hold 2 on 2D + heights (w {w}) | own views"] = M.bayes2(c, ob, mass=0.9, hold=2)
        R[f"I  two AND bayes on 2D + heights (w {w}) | own views"] = M.two_and_bayes(c, ob)
    return name, R
if __name__ == "__main__":
    with Pool(6) as p: out = dict(p.map(run, cases()))
    import pickle; pickle.dump(out, open("run2.pkl", "wb"))
    keys = list(next(iter(out.values())))
    for k in sorted(keys, key=lambda k: (k.split("|")[1], keys.index(k))):
        tally(k, {n: r[k] for n, r in out.items()})
