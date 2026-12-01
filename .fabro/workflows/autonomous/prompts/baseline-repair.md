The M5 baseline capture command node failed. Re-run the failing command
manually to see the real output, then fix the script
(.fabro/workflows/production/scripts/capture-baseline.sh) so it exits 0 only
when the M5 tree state is genuinely captured (prior commit present, no live
writers to M5-owned files, cargo is available).

Do not regenerate the pipeline. Do not modify application source. Do not
execute the production workflow. Report the concrete cause and the fix.

Use English; report user-facing notes in Russian.
