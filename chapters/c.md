# Appendix C — Finding the right electronic test references

This is an original navigation companion to the historical bibliography, not a transcription. Use the source appendix for title-level references; use a catalog or standards body to determine the current edition.

## C.1 Starting with a survey

Choose a tutorial for the vocabulary and boundaries of common test models; trace any consequential quantitative claim to a more specialized source.

## C.2 Analog and mixed-signal reading

Look for treatment of tolerances, fixture effects, dynamic converter metrics and calibrated uncertainty. Digital fault coverage alone will not answer an analog acceptance question.

## C.3 Tester programming and factory operations

Look up tester timing, resource limits and repeatability when optimizing a program. A shorter logical vector set may still cost the same handling time.

## C.4 Board and module-level methods

Use interconnect and assembly references for observations made outside a die. Pair a standard with the exact device and board documentation.

## C.5 Embedded self-test references

Compare stimulus, response compaction, initialization, and operating-mode coordination. Compare coverage only for comparable target models and observation policies.

## C.6 Timing-specific testing

Look for launch and capture assumptions, path selection and risks of untestable timing combinations. Delay screening and timing sign-off are distinct.

## C.7 Making test an architectural input

Read this area when redesigning controls, observers, wrappers or scan. Evaluate area, power and legitimate access alongside test coverage.

## C.8 Choosing fault abstractions

Seek a clear mapping between defect mechanism, behavior model, and available observations. A simple surrogate can be useful without being universal.

## C.9 Tolerating and localizing failures

Separate continued operation, error detection and repair localization. A redundancy scheme can improve availability while reducing direct visibility of a faulty component.

## C.10 Proving design properties

Use formal methods to establish statements under modeled assumptions; silicon screening still asks whether a manufactured instance conforms.

## C.11 Verification and tests above the gate level

Use architectural models for early fault and test estimates if implementation details are unavailable. Revisit measurements once netlists and interfaces stabilize.

## C.12 Testing via steady-state supply current

Look for supply current, process and temperature baselines. Historical effectiveness is not an unconditional claim for a newer technology with higher nominal leakage.

## C.13 Memory test literature

Select references that specify memory type, access model, neighbor assumptions and sequencing. Use physical adjacency claims only with compatible layout evidence.

## C.14 Processor-specific verification and screening

Distinguish architectural regression workloads from defect-directed structural testing. Combine their evidence rather than treating either as a proxy for the other.

## C.15 Understanding manufacturing defects

Read about representative physical mechanisms when simulated coverage and yield data do not agree. Process and package context matter more than the name of a surrogate.

## C.16 Integrated system checks

Use end-to-end references when modes and interfaces dominate risk. Keep component and integrated observations separately traceable.

## C.17 Modeling cost and quality tradeoffs

Include calibration, retest, yield impact, false escapes, and throughput constraints. Arithmetic without a node-level bottleneck model can misprioritize work.

## C.18 Evaluating a proposed test set

Check the numerator and denominator behind the coverage estimate, plus dropped faults, sampling and unknown handling. Save exact seeds and configuration.

## C.19 Generating useful stimuli

Choose algorithms based on permitted controls, model class, and runtime; a search unable to find a test is not a proof that one does not exist.

## C.20 Following journal work

Use peer-reviewed periodicals for methods, limitations and evidence. Compare experimental design and data before reusing a published percentage.

## C.21 Following conference and workshop work

Proceedings can surface practical results and instrumentation details sooner. Look for revisions, independent replication and stable artifacts.

## C.22 Finding reliable online resources

Historical links can change ownership or disappear. Favor stable standards catalogues, DOI records and author or institutional archives when following up.

## Worked example

To diagnose a mixed-signal board false-reject problem, start with analog measurement and uncertainty (C.2), then the fixture and board context (C.4), and finally cost and retest policy (C.17). A digital ATPG bibliography is not the first stop, even if the board contains digital control.

## Check your understanding

**Where would you look for a poor detection denominator?** Test evaluation, paired with the exact fault model. **Where do you confirm whether a historical standard is current?** The official standards catalog, not an old web list.
