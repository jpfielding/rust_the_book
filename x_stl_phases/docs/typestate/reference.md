# Flight route

[Chapters](README.md) · [Target formulas](01-signals.md)

The exercise starts on Surface. In source order, take the first outgoing edge whose target guard has positive margin throughout the last three seconds of this visit. Stay put if none qualify.

- Surface → DepartureClimb
- DepartureClimb → EnrouteClimb
- EnrouteClimb → Cruise
- Cruise → EnrouteDescent
- EnrouteDescent → TerminalApproach
- TerminalApproach → DepartureClimb
- TerminalApproach → Surface
- DepartureClimb → TerminalApproach

## Replay checkpoints

At 13 enter DepartureClimb. At 22 speed exceeds the active limit by 15 knots. Enter EnrouteClimb at 26, Cruise at 33, EnrouteDescent at 40 and TerminalApproach at 47. Go around at 53, resume approach at 59 and land at 65.

The marker types constrain legal edges. Sensor readings and elapsed time are still checked at runtime. These thresholds are exercise data.
