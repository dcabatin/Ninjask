# Team pools

Real teams to verify and benchmark the engine on. These files are not part
of the crate or the Python package.

Both pools come from the
[VGCPastes Repository](https://docs.google.com/spreadsheets/d/1axlwmzPA49rYkqXh7zHvAtSP-TKbM0ijGYBPRflLSWw),
curated by [VGCPastes](https://x.com/VGCPastes). The teams were shared
publicly by their players; most come with a tournament result. Thank you to
VGCPastes for collecting them, and to every player who published a team.

For each pool:

- `<pool>.ids`: the sheet's team ID (`MD…`, `MC…`) for each line, so any team
  can be traced to its row, its player and its paste.
- `<pool>.status.tsv`: every paste in the sheet's tab with the pinned
  Showdown's verdict. A team is in the pool when Showdown's validator accepts
  it for the regulation; duplicates are dropped.

## `vgcpastes-regmd.txt`

Reg M-D teams, one packed team per line, from the "Champions M-D" tab.
Snapshot of 8 December 2026: 171 teams in the sheet, all legal and distinct.

## `vgcpastes-regmc.txt`

Reg M-C teams from the "Champions M-C" tab (every one of them is also legal
in Reg M-D). Snapshot of 4 November 2026: 780 teams in the sheet, 775 legal,
766 distinct.

## Rebuilding

Pastes are cached in `data/derived/vgcpastes/<reg>/`:

```sh
python scripts/build_vgcpastes_pool.py              # Reg M-D
python scripts/build_vgcpastes_pool.py --reg regmc  # Reg M-C
```

Use a pool with the checks, for example
`python scripts/check_reference.py --pool pools/vgcpastes-regmd.txt --games 1000`.
