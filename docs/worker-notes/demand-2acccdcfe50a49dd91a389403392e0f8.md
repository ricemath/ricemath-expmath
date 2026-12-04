Plan: add 23 UDFs (udf_list.h rows, xll.c helpers), tests/replay.c (included by harness.c, replays R lines of the results file), harness.c checks.
Why: the gate compiles only harness.c, so replay.c is #included; the gate is not edited.
Design: one table of 27 functions (number as in the results file) with UDF shape; slots decoded by kind (f float, n number, i int64 bits, u uint64 bits).
Rule R6(j): rows with an integer above 2^53 are skipped by one exact rule and counted.
