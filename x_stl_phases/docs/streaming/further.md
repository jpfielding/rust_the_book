# Further exercises

[Chapters](README.md) · [Complete listing](complete.md)

1. Insert a speed change at 3.5 seconds using Duration::milliseconds. Which checks change? Confirm that a decision at 3 stays identical.
2. Compare the bounded replay with a second Feed retaining the entire recording. Compare live decisions and margins at every tick. Exclude older evidence outside each requested interval.
3. Add a nested temporal rule. Derive its required history by adding spans along each nested path and taking the maximum across branches. Extend the evaluator before using it in a guard. The current held helper accepts only instantaneous children.
4. Inject a burst before the next decision. Verify that Full leaves previously accepted evidence intact. Choose a producer rate bound and queue allowance before increasing capacity.
