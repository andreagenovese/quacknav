import sys, numpy as np, pickle
from multiprocessing import Pool
from core import *
import methods as M
def run(name):
    c = Case(name); R = {}
    own = M.observe(c); pol = M.observe_given(c, M.pollen_stops(c)); walk = M.walking(c)
    for tag, obs in (("own", own), ("Pollen", pol)):
        mw = M.merged(obs, walk)
        for ws in (3.0, 6.0):
            for mass in (0.8, 0.9, 0.95):
                for bar in (0.03, 0.04, 0.05):
                    for ns in (1, 2):
                        R[f"walk x{ws:.0f} mass {mass} fit {bar} at {ns} stop(s) | {tag}"] = M.bayes2(c, mw, mass=mass, walk_scale=ws, abs_bar=bar, abs_stops=ns)
        for mass in (0.8, 0.9, 0.95):
            for bar in (0.03, 0.04):
                R[f"no walk mass {mass} fit {bar} at 1 stop(s) | {tag}"] = M.bayes2(c, obs, mass=mass, abs_bar=bar)
        R[f"walk x3 mass 0.9 fit 0.04 hits 0.6 | {tag}"] = M.bayes2(c, mw, mass=0.9, abs_bar=0.04, hit_min=0.6)
        R[f"walk x3 mass 0.9 fit 0.04 hits 0.5 | {tag}"] = M.bayes2(c, mw, mass=0.9, abs_bar=0.04, hit_min=0.5)
    return name, R
if __name__ == "__main__":
    with Pool(6) as p: out = dict(p.map(run, cases()))
    pickle.dump(out, open("run3.pkl", "wb"))
    keys = list(next(iter(out.values())))
    for k in sorted(keys, key=lambda k: (k.split("|")[1], keys.index(k))):
        tally(k, {n: r[k] for n, r in out.items()})
