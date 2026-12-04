Plan: add 23 UDFs (udf_list.h rows, xll.c helpers), tests/replay.c (included by harness.c, replays R lines of the results file), harness.c checks.
Why: the gate compiles only harness.c, so replay.c is #included; the gate is not edited.
Design: one table of 27 functions (number as in the results file) with UDF shape; slots decoded by kind (f float, n number, i int64 bits, u uint64 bits).
Rule R6(j): rows with an integer above 2^53 are skipped by one exact rule and counted.
- 2026-12-04T15:43:06Z launcher: no commit for 60 s; 455 s elapsed. Files changed so far: docs/worker-notes/demand-2acccdcfe50a49dd91a389403392e0f8.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.c.
- 2026-12-04T15:44:07Z launcher: no commit for 60 s; 515 s elapsed. Files changed so far: docs/worker-notes/demand-2acccdcfe50a49dd91a389403392e0f8.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.c.
- 2026-12-04T15:45:08Z launcher: no commit for 60 s; 576 s elapsed. Files changed so far: docs/worker-notes/demand-2acccdcfe50a49dd91a389403392e0f8.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.c.
- 2026-12-04T15:46:08Z launcher: no commit for 60 s; 637 s elapsed. Files changed so far: docs/worker-notes/demand-2acccdcfe50a49dd91a389403392e0f8.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.c.
- 2026-12-04T15:47:09Z launcher: no commit for 60 s; 698 s elapsed. Files changed so far: docs/worker-notes/demand-2acccdcfe50a49dd91a389403392e0f8.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.c.
- 2026-12-04T15:48:10Z launcher: no commit for 60 s; 758 s elapsed. Files changed so far: docs/worker-notes/demand-2acccdcfe50a49dd91a389403392e0f8.md, excel-xll/src/udf_list.h, excel-xll/src/xll.c, excel-xll/tests/harness.c, excel-xll/tests/replay.c.
