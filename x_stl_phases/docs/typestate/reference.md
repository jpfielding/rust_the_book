# The town loop

[Chapters](README.md) · [Legal edges](../visual-guide.md#drivers) · [Policy table](../visual-guide.md#rules)

## Arrival log

Read each row left to right. Each pair is an individual observation written as channel(time, value). End each row with the indicated tick. Unlisted channels stay silent.

| Before the tick | Tick |
|---|---:|
| speed(0,20), red(0,1), zone(0,0), at_light(0,0), inside(0,0), highway(0,0) | 0 |
| speed(1,4), zone(2,1), at_light(2,1) | 2 |
| speed(3,0) | 4 |
| speed(5,8), red(5,0), at_light(5,0), zone(6,2), inside(6,1) | 6 |
| speed(7,52), zone(8,3), inside(8,0), highway(8,1) | 8 |
| speed(9,68) | 10 |
| speed(11,22), zone(12,0), highway(12,0) | 12 |

## Expected reports

| Second | Phase | Local margins | moving-limit |
|---:|---|---|---:|
| 0 | Town | town-speed +5 | +55 |
| 2 | StopLight | red-stop −0.5 | +71 |
| 4 | StopLight | red-stop +0.5 | +75 |
| 6 | Intersection | clear-entry +0.5, crossing-speed +7 | +67 |
| 8 | Interstate | highway-speed +13, approach-speed +18 | +23 |
| 10 | Interstate | highway-speed −3, approach-speed +2 | +7 |
| 12 | Town | town-speed +3 | +53 |

Remove red(5,0) and replay. At 6 clear-entry changes to −0.5. The location and both speed checks are unchanged.
