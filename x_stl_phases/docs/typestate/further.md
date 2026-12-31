# Experiments on the same road

[Chapters](README.md) · [Visual guide](../visual-guide.md)

1. Delay zone(2,1) until second 4. Compare which driver catches the rolling stop at 2.
2. Change speed(9,68) to 72. Predict all three margins at 10 before running the test.
3. Remove the inside update at 6. Trace why the detector route gets stuck even while fresh speed readings arrive. Design a separate unknown-location report.
4. Give approach-speed an entry-local window by tracking the last change time. Compare its first interstate result with the continuous version. Keep the same feed.
