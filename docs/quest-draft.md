# Tazup Quest — draft (2026-12-31, founder request: Riemann-level launch goal)

Criteria: compute-bound, learning-shaped (failures teach), publicly
verifiable, frontier-but-reachable, legible to non-mathematicians.

## Candidates (researched 2026-12-31)
1. Ramsey R(5,5): 43<=R<=46 since Exoo 1989 / Angeltveit-McKay 2024.
   Exact value likely 43, proof hard. BUT other Ramsey lower bounds
   fall regularly to AI-guided search (2026: R(4,15),R(5,10),R(7,13),
   R(10,12) raised Dec 2026; AlphaEvolve nine bounds Mar 2026).
   Legible: "party where 5 mutual friends/strangers unavoidable".
   Certificate = coloring, checkable in seconds.
2. Busy Beaver BB(6): 608 holdout machines (Oct 2026), some encode
   Collatz-like problems; may never be determined. Settling individual
   holdouts is real progress; existing bbchallenge community.
3. Cap sets: dim8 record 512 (FunSearch), dim9 1104 (Nov 2026).
   Tao's favourite open question. Certificate trivially checkable.
   Less legible to public than Ramsey party problem.

## Recommendation
Flagship: RAMSEY QUEST. Public goal: hunt Ramsey colorings that raise
known lower bounds, R(5,5) as the named summit (43-46), nearer peaks
(other R(s,t)) as milestones. Why: most legible story, certificates
anyone can verify, records demonstrably fall to distributed AI-guided
search, every failed coloring teaches the brain search structure.
Brain learns from attempts (public log), nodes run verified search
units for credits, scoreboard live on tazup.com.

## Milestones
M-1 (founder 2027-01-01): hello world in Rust — task, attempt,
rustc verification, learn from failure. Then small verified
programs, then search programs. Goal before Ramsey: it can start
building itself.
M0: reproduce known colorings (R(4,4)=18 control, Exoo 42) in public.
M1: search infra on micros + home PCs; verified-work credits.
M2: first novel coloring / bound improvement on any R(s,t).
M3: R(5,5) summit attempt: 43-vertex coloring or bound narrowing.

Honest caveat: R(5,5) exact may take years/never; milestones must be
real wins en route, no claiming summit on a schedule.
