# expmath, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-expmath/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-expmath/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-expmath/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-expmath/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-expmath/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-expmath/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-expmath/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-expmath/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-expmath/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-expmath/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-expmath/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-expmath/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-expmath/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-expmath/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-expmath/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-expmath/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-expmath/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-expmath/blob/main/cobol/README.md) | [Blood](https://github.com/ricemath/ricemath-expmath/blob/main/blood/README.md)

`ricemath-expmath` is a library of tools for number puzzles. You give it a number, and it helps you find a simple pattern in it. For example, it can turn 3.14159 into the fraction 355/113. It can also find a formula for a number that you measured or computed. A program calls the functions. Each function gives an exact whole-number answer when it can.

COBOL has no package of its own. A COBOL program calls the C library `ricemath_expmath_capi` with the `CALL` statement. The copybooks in `cobol/copy/` give the names of the result codes, the constants and the error detail. Each function in this page has a section with its call, inputs, result and errors.

## Install

You need GnuCOBOL 3.0 or later (`cobc`) and the Rust tools to build the C library. Build the library from a checkout of this repository:

```sh
git clone https://github.com/ricemath/ricemath-expmath.git
cd ricemath-expmath
cargo build --release -p ricemath-expmath-capi
```

This makes `target/release/libricemath_expmath_capi.so` and `.a`. Compile your program with the copybook folder and the library. Use `-fstatic-call` so that `cobc` links each called name when it builds the program:

```sh
cobc -x -free -fnot-reserved=AT -fstatic-call -I cobol/copy -o pellnth \
    cobol/examples/PELLNTH.cob -L target/release -lricemath_expmath_capi
LD_LIBRARY_PATH=target/release ./pellnth
```

- Compiler: GnuCOBOL 3.0 or later.
- Platforms: any platform where the C library builds and `cobc` runs.
- To run the tests of this folder, use `bash cobol/run-tests.sh`. It stops with an error when `cobc` or the library is missing.

## Quick start

This program finds the third positive solution of x times x minus 2 times y times y equals 1. Then it asks for the same with n = 4, which is a square, and reads the error. It is the file `cobol/examples/PELLNTH.cob`.

```cobol
>>SOURCE FREE
*> Find the third solution of x*x - 2*y*y = 1, then ask for a square n and read the error.
IDENTIFICATION DIVISION.
PROGRAM-ID. PELLNTH.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "RMCODES.cpy".
COPY "RMDETAIL.cpy".
01 N BINARY-DOUBLE UNSIGNED.
01 K BINARY-LONG UNSIGNED.
01 OUT-X BINARY-DOUBLE UNSIGNED.
01 OUT-Y BINARY-DOUBLE UNSIGNED.
01 STATUS-CODE BINARY-LONG.
01 KIND BINARY-LONG.
01 POSITION-OF-ARG BINARY-LONG.
PROCEDURE DIVISION.
MAIN.
    MOVE 2 TO N
    MOVE 3 TO K
    CALL "rm_expmath_pell_nth" USING BY VALUE N K
        BY REFERENCE OUT-X OUT-Y RM-DETAIL RETURNING STATUS-CODE
    DISPLAY "status " STATUS-CODE " x " OUT-X " y " OUT-Y
    MOVE 4 TO N
    MOVE 1 TO K
    INITIALIZE RM-DETAIL
    CALL "rm_expmath_pell_nth" USING BY VALUE N K
        BY REFERENCE OUT-X OUT-Y RM-DETAIL RETURNING STATUS-CODE
    COMPUTE KIND = FUNCTION MOD(STATUS-CODE, 256)
    COMPUTE POSITION-OF-ARG = STATUS-CODE / 256 - 1
    DISPLAY "status " STATUS-CODE " kind " KIND " argument " POSITION-OF-ARG
    INSPECT RM-D-FIELD REPLACING ALL LOW-VALUE BY SPACE
    DISPLAY "field " FUNCTION TRIM(RM-D-FIELD)
    STOP RUN.
```

The real output of this program is:

```
status +0000000000 x 00000000000000000099 y 00000000000000000070
status +0000000257 kind +0000000001 argument +0000000000
field n
```

## How to read an error

Each function returns a status number. The value 0 means that all went well. A number that is not 0 is a kind plus 256 times (the place of the wrong argument plus 1). The place of the first argument is 0.

- Kind 1, `RM-INVALID-INPUT`: an argument is wrong. The field `RM-D-FIELD` of the detail group names it.
- Kind 2, `RM-NO-VALUE`: the input is fine, but the function has no answer, or the answer does not fit.
- Kind 3, `RM-NULL-POINTER`; kind 4, `RM-PANIC`; kind 5, `RM-UNKNOWN-ERROR`: these show a fault of the program or the library.

The texts of the error record (`RM-D-FIELD` and `RM-D-REASON`) end with NUL bytes, so a DISPLAY shows them as NUL bytes in a file or a pipe; before the DISPLAY, use `INSPECT RM-D-FIELD REPLACING ALL LOW-VALUE BY SPACE` and show the field with `FUNCTION TRIM`.

To get the kind, compute `FUNCTION MOD(status, 256)`. In the example, the status 257 is kind 1 at place 0, and the field is `n`. Pass `RM-DETAIL` as the last argument of each call and use `INITIALIZE RM-DETAIL` before the call. Do not let a COBOL paragraph that the C library calls back raise an error: a callback must not cross the C call.

## Numbers and units

- `COMP-2` is a double, `COMP-1` is a single float. A float passed `BY VALUE` travels as a double whose low four bytes hold the float.
- Whole numbers: `BINARY-DOUBLE` is a signed 64-bit number, `BINARY-DOUBLE UNSIGNED` is an unsigned one, `BINARY-LONG` is 32 bits.
- Sizes (`size_t`) are `BINARY-DOUBLE UNSIGNED`.
- A function with a name that ends in `_f32` has the single-precision form. Its arguments and results are floats.
- A number of more than 18 digits does not fit a COBOL display field. Use a binary field.
- Do not compute `2 ** -52` in the program after a call into the C library: the run can stop with SIGFPE. Move the value instead.

## Functions

Each section gives the C name, the call, the inputs, the result and the errors. The C header is `capi/include/ricemath_expmath.h`.

### version

Call: `CALL "rm_expmath_version" RETURNING version-pointer`, where
`version-pointer` has `USAGE POINTER`. There are no arguments and no detail record.
The result points to a NUL-terminated version string owned by the C library.
Use `SET ADDRESS OF version-text TO version-pointer` with a based text field to
read it; do not free or modify it. This call has no error status.

### cf_terms

**In plain words:** Writes a number as a continued fraction, a list of whole numbers. Use it when you want to see the best simple fractions hidden in a number. It reads the exact value that the computer stores, not the decimal that you typed.

Call: `CALL "rm_expmath_cf_terms" USING ... RETURNING status`. Arguments in order:

1. `x`: by value, COMP-2.
2. `terms`: by reference, a table of BINARY-DOUBLE (output).
3. `terms_len`: by value, BINARY-DOUBLE UNSIGNED.
4. `out_n`: by reference, one item of BINARY-DOUBLE UNSIGNED (output).
5. `out_complete`: by reference, one item of BINARY-LONG (output).
6. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `x`: the number to expand (`f32` or `f64`, no unit). It must be finite. It must be 0, or its size must be from 2^-62 up to (not including) 2^62. `terms`: an empty list that the function fills. It must have room for at least 1 term.
- **Result:** the count of terms written, and `true` if the list holds the whole expansion. `false` means the list was too short.
- **It fails when:** `x` is not finite (`NaN` or infinite); `terms` is empty; `x` is not 0 and is outside the allowed size; or a term does not fit in a 64-bit whole number.

### convergents

**In plain words:** Turns a list of continued-fraction terms into the simple fractions that they give. Use it when you want the numerators and denominators as exact whole numbers.

Call: `CALL "rm_expmath_convergents" USING ... RETURNING status`. Arguments in order:

1. `terms`: by reference, a table of BINARY-DOUBLE (input).
2. `terms_len`: by value, BINARY-DOUBLE UNSIGNED.
3. `p`: by reference, a table of BINARY-DOUBLE (output).
4. `p_len`: by value, BINARY-DOUBLE UNSIGNED.
5. `q`: by reference, a table of BINARY-DOUBLE (output).
6. `q_len`: by value, BINARY-DOUBLE UNSIGNED.
7. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `terms`: the continued-fraction terms (whole numbers). It must hold at least 1 term. After the first term, each term must be 1 or more. `p`: a list for the numerators. It must have one entry for each term. `q`: a list for the denominators. It must have one entry for each term.
- **Result:** nothing on success. The lists `p` and `q` hold the fractions p/q, one for each term.
- **It fails when:** `terms` is empty or has a term below 1 after the first; `p` or `q` has the wrong length; or a number does not fit in a 64-bit whole number.

### cf_value

**In plain words:** Gives the number that a list of continued-fraction terms stands for. Use it to go back from the terms to a normal number.

Call: `CALL "rm_expmath_cf_value" USING ... RETURNING status`. Arguments in order:

1. `terms`: by reference, a table of BINARY-DOUBLE (input).
2. `terms_len`: by value, BINARY-DOUBLE UNSIGNED.
3. `out`: by reference, a table of COMP-2 (output).
4. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `terms`: the continued-fraction terms (whole numbers). It must hold at least 1 term. After the first term, each term must be 1 or more.
- **Result:** the value as `f32` or `f64`, as you choose.
- **It fails when:** `terms` is empty or has a term below 1 after the first; or the value is not finite.

### best_rational

**In plain words:** Finds the fraction that is closest to a number when the bottom of the fraction may not be too big. Use it when you want a simple fraction, such as 22/7 for pi, and you know the largest bottom number that you accept.

Call: `CALL "rm_expmath_best_rational" USING ... RETURNING status`. Arguments in order:

1. `x`: by value, COMP-2.
2. `max_den`: by value, BINARY-LONG UNSIGNED.
3. `out_p`: by reference, one item of BINARY-DOUBLE (output).
4. `out_q`: by reference, one item of BINARY-LONG UNSIGNED (output).
5. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `x`: the number to approximate (`f32` or `f64`, no unit). It must be finite. `max_den`: the largest denominator allowed (whole number). It must be from 1 up to 2^31.
- **Result:** the numerator and the denominator, as a pair of whole numbers.
- **It fails when:** `x` is not finite; `max_den` is outside 1 to 2^31; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30.

### rational_within

**In plain words:** Finds the fraction with the smallest bottom number that is still close enough to a number. Use it when you know how much error you accept, and you want the simplest fraction.

Call: `CALL "rm_expmath_rational_within" USING ... RETURNING status`. Arguments in order:

1. `x`: by value, COMP-2.
2. `tol`: by value, COMP-2.
3. `out_p`: by reference, one item of BINARY-DOUBLE (output).
4. `out_q`: by reference, one item of BINARY-LONG UNSIGNED (output).
5. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `x`: the number to approximate (`f32` or `f64`, no unit). It must be finite. `tol`: the largest error that you accept, same type as `x`. It must be finite and from 2^-30 to 2^30.
- **Result:** the numerator and the denominator, as a pair of whole numbers.
- **It fails when:** `x` or `tol` is not finite; `tol` is outside 2^-30 to 2^30; or `x` is not 0 and its size is outside 2^-30 up to (not including) 2^30.

### sqrt_cf

**In plain words:** Gives the continued fraction of the square root of a whole number. The terms repeat after a while. Use it to see the pattern of a square root, or as the first step to solve a Pell equation.

Call: `CALL "rm_expmath_sqrt_cf" USING ... RETURNING status`. Arguments in order:

1. `n`: by value, BINARY-DOUBLE UNSIGNED.
2. `terms`: by reference, a table of BINARY-DOUBLE UNSIGNED (output).
3. `terms_len`: by value, BINARY-DOUBLE UNSIGNED.
4. `out_a0`: by reference, one item of BINARY-DOUBLE UNSIGNED (output).
5. `out_period`: by reference, one item of BINARY-DOUBLE UNSIGNED (output).
6. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `n`: the whole number (0 to 2^64 minus 1). `terms`: a list that the function fills with the repeating terms. It may be empty or short.
- **Result:** the first term and the length of the repeating part. A perfect square gives length 0 and leaves `terms` as it was. The function writes at most one full period.
- **It fails when:** it never fails. A short `terms` list only means that some terms are not written.

### pell

**In plain words:** Solves the Pell equation: it finds the smallest whole numbers x and y with x times x minus n times y times y equal to 1. Use it when you need whole-number solutions of this equation.

Call: `CALL "rm_expmath_pell" USING ... RETURNING status`. Arguments in order:

1. `n`: by value, BINARY-DOUBLE UNSIGNED.
2. `out_x`: by reference, one item of BINARY-DOUBLE UNSIGNED (output).
3. `out_y`: by reference, one item of BINARY-DOUBLE UNSIGNED (output).
4. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `n`: the whole number in the equation (0 to 2^64 minus 1). It must not be a perfect square.
- **Result:** the pair (x, y), the smallest solution with y above 0.
- **It fails when:** `n` is a perfect square (this includes 0 and 1); or x or y does not fit in a 64-bit whole number.

### pade

**In plain words:** Turns the first terms of a power series into a fraction of two short polynomials. Use it when a long sum of powers is slow or poor, and you want a short formula that matches it.

Call: `CALL "rm_expmath_pade" USING ... RETURNING status`. Arguments in order:

1. `c`: by reference, a table of COMP-2 (input).
2. `c_len`: by value, BINARY-DOUBLE UNSIGNED.
3. `num`: by reference, a table of COMP-2 (output).
4. `num_len`: by value, BINARY-DOUBLE UNSIGNED.
5. `den`: by reference, a table of COMP-2 (output).
6. `den_len`: by value, BINARY-DOUBLE UNSIGNED.
7. `work`: by reference, a table of COMP-2 (output).
8. `work_len`: by value, BINARY-DOUBLE UNSIGNED.
9. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `c`: the series factors, from the lowest power up (`f32` or `f64`, no unit). It needs at least L + M + 1 entries, all finite, where L is the length of `num` minus 1 and M is the length of `den` minus 1. `num`: a list for the top polynomial. It must not be empty. `den`: a list for the bottom polynomial. It must not be empty. `work`: a scratch list. It needs at least M times (M + 1) entries.
- **Result:** nothing on success. `num` and `den` hold the factors from the lowest power up. The first entry of `den` is 1.
- **It fails when:** `num` or `den` is empty; `c` is too short or has a value that is not finite; `work` is too short; the equations have no single answer; or an answer is not finite.

### pade_eval

**In plain words:** Gives the value of a fraction of two polynomials at one point. Use it to check or use the result of `pade`.

Call: `CALL "rm_expmath_pade_eval" USING ... RETURNING status`. Arguments in order:

1. `num`: by reference, a table of COMP-2 (input).
2. `num_len`: by value, BINARY-DOUBLE UNSIGNED.
3. `den`: by reference, a table of COMP-2 (input).
4. `den_len`: by value, BINARY-DOUBLE UNSIGNED.
5. `x`: by value, COMP-2.
6. `out`: by reference, a table of COMP-2 (output).
7. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `num`: the top polynomial factors, from the lowest power up. It must be finite and not empty. `den`: the bottom polynomial factors, from the lowest power up. It must be finite and not empty. `x`: the point (same type, no unit). It must be finite.
- **Result:** the value of the top divided by the bottom at `x`.
- **It fails when:** `num`, `den` or `x` is empty or not finite; the bottom is zero at `x`; or the result is not finite.

### pslq

**In plain words:** Looks for whole numbers that combine a list of numbers into zero. Use it when you think that numbers such as ln 2, ln 3 and ln 6 are tied by a simple rule. A result is a strong hint, not a proof.

Call: `CALL "rm_expmath_pslq" USING ... RETURNING status`. Arguments in order:

1. `x`: by reference, a table of COMP-2 (input).
2. `x_len`: by value, BINARY-DOUBLE UNSIGNED.
3. `max_coeff`: by value, BINARY-DOUBLE.
4. `max_iter`: by value, BINARY-LONG UNSIGNED.
5. `rel`: by reference, a table of BINARY-DOUBLE (output).
6. `rel_len`: by value, BINARY-DOUBLE UNSIGNED.
7. `out`: by reference, a table of BINARY-LONG UNSIGNED (output).
8. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `x`: the numbers (`f32` or `f64`, no unit). There must be 2 to 8, all finite. `max_coeff`: the largest whole-number factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `rel`: a list for the answer. It must have one entry for each number in `x`.
- **Result:** the count of steps that the search took. `rel` holds the whole-number factors.
- **It fails when:** `x` has fewer than 2 or more than 8 entries, or a value is not finite; `rel` has the wrong length; `max_coeff` is below 1; or no relation is found within `max_coeff`, the norm bound or `max_iter` steps.

### lll_reduce

**In plain words:** Makes the vectors of a lattice short and nearly at right angles, and it keeps the same lattice. Use it when you have a list of whole-number vectors and you want a simpler list that gives the same points.

Call: `CALL "rm_expmath_lll_reduce" USING ... RETURNING status`. Arguments in order:

1. `basis`: by reference, a table of BINARY-DOUBLE (output).
2. `basis_len`: by value, BINARY-DOUBLE UNSIGNED.
3. `dim`: by value, BINARY-DOUBLE UNSIGNED.
4. `out`: by reference, a table of BINARY-LONG UNSIGNED (output).
5. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `basis`: the vectors, one after the other, as whole numbers. Each entry must not be above 2^20 in size. There may be 1 to 8 vectors, and the vectors must not depend on each other. `dim`: the length of each vector. It must be from 1 to 8.
- **Result:** the count of swaps made. `basis` holds the reduced vectors.
- **It fails when:** `dim` is outside 1 to 8; the length of `basis` is not `dim` times 1 to 8; an entry is above 2^20; the vectors depend on each other (this includes a zero vector); or a number overflows.

### constant

**In plain words:** Gives a well-known constant, such as pi or e, as an `f32` or `f64` number. Use it when you need the nearest stored value of the constant, and the same bits on every computer.

Call: `CALL "rm_expmath_constant" USING ... RETURNING status`. Arguments in order:

1. `c`: by value, BINARY-LONG.
2. `out`: by reference, a table of COMP-2 (output).
3. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `c`: the name of the constant, from the list `Constant`: `Pi`, `E`, `Ln2`, `Ln10`, `Sqrt2`, `Sqrt3`, `GoldenRatio`, `EulerGamma`, `Catalan`, `Zeta3`, `Khinchin` and `Glaisher`.
- **Result:** the constant as `f32` or `f64`, as you choose.
- **It fails when:** it never fails.

### constant_dd

**In plain words:** Gives a well-known constant with about twice the digits of an `f64`. Use it when one `f64` does not hold enough digits.

Call: `CALL "rm_expmath_constant_dd" USING ... RETURNING status`. Arguments in order:

1. `c`: by value, BINARY-LONG.
2. `out_hi`: by reference, one item of COMP-2 (output).
3. `out_lo`: by reference, one item of COMP-2 (output).
4. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `c`: the name of the constant, from the list `Constant` (see `constant`).
- **Result:** two `f64` numbers, `hi` and `lo`. Add them to get the value. `lo` is very small next to `hi`.
- **It fails when:** it never fails.

### find_poly

**In plain words:** Looks for a polynomial with whole-number factors that has your number as a root. Use it when you suspect that a number is an algebraic number, such as the square root of 2. A result is a candidate, not a proof.

Call: `CALL "rm_expmath_find_poly" USING ... RETURNING status`. Arguments in order:

1. `x`: by value, COMP-2.
2. `max_coeff`: by value, BINARY-DOUBLE.
3. `max_iter`: by value, BINARY-LONG UNSIGNED.
4. `coeffs`: by reference, a table of BINARY-DOUBLE (output).
5. `coeffs_len`: by value, BINARY-DOUBLE UNSIGNED.
6. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `x`: the number (`f32` or `f64`, no unit). It must be finite. `max_coeff`: the largest factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `coeffs`: a list for the factors, from the lowest power up. It must have 2 to 8 entries. The length sets the highest power plus 1.
- **Result:** nothing on success. `coeffs` holds the factors. For the square root of 2 you get -2, 0, 1, which means x times x minus 2.
- **It fails when:** `x` is not finite; `coeffs` has fewer than 2 or more than 8 entries; `max_coeff` is below 1; or no relation is found within the limits.

### identify_linear

**In plain words:** Looks for a simple rule that ties your number to known numbers, such as pi. Use it when you think that your number is a fraction-sized mix of constants. A result is a candidate, not a proof.

Call: `CALL "rm_expmath_identify_linear" USING ... RETURNING status`. Arguments in order:

1. `x`: by value, COMP-2.
2. `basis`: by reference, a table of COMP-2 (input).
3. `basis_len`: by value, BINARY-DOUBLE UNSIGNED.
4. `max_coeff`: by value, BINARY-DOUBLE.
5. `max_iter`: by value, BINARY-LONG UNSIGNED.
6. `coeffs`: by reference, a table of BINARY-DOUBLE (output).
7. `coeffs_len`: by value, BINARY-DOUBLE UNSIGNED.
8. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `x`: the number (`f32` or `f64`, no unit). It must be finite. `basis`: the known numbers. There must be 1 to 7, all finite. `max_coeff`: the largest factor that you accept. It must be 1 or more. `max_iter`: the most steps that the search may take (whole number). `coeffs`: a list for the factors. It must have one entry for `x` and one for each known number, so 2 to 8 entries.
- **Result:** nothing on success. `coeffs` holds the factor of `x` first, then the factor of each known number, and a mix of them with `x` gives zero. Example: 2, -1, -4 for x equal to 0.5 plus 2 times pi means 2x minus 1 minus 4 pi equal to zero.
- **It fails when:** `x` or a known number is not finite; `basis` has fewer than 1 or more than 7 entries; `coeffs` has the wrong length; `max_coeff` is below 1; no relation is found within the limits; or the relation does not use `x`.

### hermite_normal_form

**In plain words:** Puts a whole-number matrix in a standard row form. Use it to compare the sets of points made by its rows.

Call: `CALL "rm_expmath_hermite_normal_form" USING ... RETURNING status`. Arguments in order:

1. `a`: by reference, a table of BINARY-DOUBLE (output).
2. `a_len`: by value, BINARY-DOUBLE UNSIGNED.
3. `cols`: by value, BINARY-DOUBLE UNSIGNED.
4. `out`: by reference, a table of BINARY-DOUBLE UNSIGNED (output).
5. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `cols`: 1 through 8. `a`: 1 through 8 rows; abs(entry) <= 2^20.
- **Result:** rank: whole number, independent row count; a: list of whole numbers, standard row form. All entries have no unit.
- **It fails when:** invalid_input: wrong shape or entry above 2^20; correct cols and a. no_value: integer overflow; use smaller entries.

### smith_normal_form

**In plain words:** Finds the whole-number factors that describe a matrix in diagonal form. Each nonzero factor divides the next one.

Call: `CALL "rm_expmath_smith_normal_form" USING ... RETURNING status`. Arguments in order:

1. `a`: by reference, a table of BINARY-DOUBLE (output).
2. `a_len`: by value, BINARY-DOUBLE UNSIGNED.
3. `cols`: by value, BINARY-DOUBLE UNSIGNED.
4. `diag`: by reference, a table of BINARY-DOUBLE (output).
5. `diag_len`: by value, BINARY-DOUBLE UNSIGNED.
6. `out`: by reference, a table of BINARY-DOUBLE UNSIGNED (output).
7. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `cols`: 1 through 8. `a`: 1 through 8 rows; abs(entry) <= 2^20. `diag`: At least min(rows, cols) entries.
- **Result:** rank: whole number, nonzero factor count; diag: list of whole numbers, positive factors dividing the next, then zeros; a: list of whole numbers, overwritten work matrix. All entries have no unit.
- **It fails when:** invalid_input: wrong shape, large entries or short diag; correct the matrix and provide min(rows, cols) output entries. no_value: integer overflow; use smaller entries.

### integer_kernel

**In plain words:** Finds whole-number vectors that a matrix sends to zero. Use these vectors to describe all whole-number solutions of the zero equation.

Call: `CALL "rm_expmath_integer_kernel" USING ... RETURNING status`. Arguments in order:

1. `a`: by reference, a table of BINARY-DOUBLE (input).
2. `a_len`: by value, BINARY-DOUBLE UNSIGNED.
3. `cols`: by value, BINARY-DOUBLE UNSIGNED.
4. `kernel`: by reference, a table of BINARY-DOUBLE (output).
5. `kernel_len`: by value, BINARY-DOUBLE UNSIGNED.
6. `out`: by reference, a table of BINARY-DOUBLE UNSIGNED (output).
7. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `cols`: Positive; rows + cols <= 8. `a`: Positive rows; rows + cols <= 8; abs(entry) <= 2^20. `kernel`: At least cols * cols entries.
- **Result:** rank: whole number, kernel dimension; kernel: list of whole numbers, first rank * cols entries form a row basis, remaining entries zero. All entries have no unit.
- **It fails when:** invalid_input: wrong shape, large entries or short kernel; meet rows + cols <= 8 and provide cols squared entries. no_value: integer overflow; use smaller entries.

### solve_integer

**In plain words:** Finds one whole-number vector that solves a matrix equation. Use it when each unknown must be a whole number.

Call: `CALL "rm_expmath_solve_integer" USING ... RETURNING status`. Arguments in order:

1. `a`: by reference, a table of BINARY-DOUBLE (input).
2. `a_len`: by value, BINARY-DOUBLE UNSIGNED.
3. `cols`: by value, BINARY-DOUBLE UNSIGNED.
4. `b`: by reference, a table of BINARY-DOUBLE (input).
5. `b_len`: by value, BINARY-DOUBLE UNSIGNED.
6. `x`: by reference, a table of BINARY-DOUBLE (output).
7. `x_len`: by value, BINARY-DOUBLE UNSIGNED.
8. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `cols`: Positive; rows + cols <= 8. `a`: Positive rows; rows + cols <= 8; abs(entry) <= 2^20. `b`: One entry per row; abs(entry) <= 2^20. `x`: At least cols entries.
- **Result:** One integer solution, one entry per column; extra entries are zero. All entries have no unit.
- **It fails when:** invalid_input: wrong shape, large entries, wrong b length or short x; correct the listed limits. no_value: integer overflow or no integer solution; reduce entries or change the equation.

### series_reciprocal

**In plain words:** Finds the first power-series factors of one divided by a series. Use it to divide series without choosing a value of x.

Call: `CALL "rm_expmath_series_reciprocal" USING ... RETURNING status`. Arguments in order:

1. `f`: by reference, a table of COMP-2 (input).
2. `f_len`: by value, BINARY-DOUBLE UNSIGNED.
3. `out`: by reference, a table of COMP-2 (output).
4. `out_len`: by value, BINARY-DOUBLE UNSIGNED.
5. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. First entry must be nonzero. `out`: 1 through 32 entries. `out_len`: 1 through 32.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.
- **It fails when:** invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients. no_value: a computed coefficient is not finite; reduce the input magnitudes.

### series_exp

**In plain words:** Finds the first power-series factors of the exponential of a series. Use it to build a series for exp(f(x)).

Call: `CALL "rm_expmath_series_exp" USING ... RETURNING status`. Arguments in order:

1. `f`: by reference, a table of COMP-2 (input).
2. `f_len`: by value, BINARY-DOUBLE UNSIGNED.
3. `out`: by reference, a table of COMP-2 (output).
4. `out_len`: by value, BINARY-DOUBLE UNSIGNED.
5. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. `out`: 1 through 32 entries. `out_len`: 1 through 32.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.
- **It fails when:** invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients. no_value: a computed coefficient is not finite; reduce the input magnitudes.

### series_log

**In plain words:** Finds the first power-series factors of the natural logarithm of a series. Use it to build a series for ln(f(x)).

Call: `CALL "rm_expmath_series_log" USING ... RETURNING status`. Arguments in order:

1. `f`: by reference, a table of COMP-2 (input).
2. `f_len`: by value, BINARY-DOUBLE UNSIGNED.
3. `out`: by reference, a table of COMP-2 (output).
4. `out_len`: by value, BINARY-DOUBLE UNSIGNED.
5. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `f`: At least out_len entries in increasing powers; used entries must be finite. Extra inputs are ignored. First entry must be positive. `out`: 1 through 32 entries. `out_len`: 1 through 32.
- **Result:** The requested count of series coefficients in increasing powers. All entries have no unit.
- **It fails when:** invalid_input: output length or used input coefficients fail the listed limits; correct the length and coefficients. no_value: a computed coefficient is not finite; reduce the input magnitudes.

### quadratic_cf

**In plain words:** Writes a number of the form (p plus the square root of d) divided by q as a continued fraction. It gives the first terms and the part that repeats.

Call: `CALL "rm_expmath_quadratic_cf" USING ... RETURNING status`. Arguments in order:

1. `p`: by value, BINARY-DOUBLE.
2. `q`: by value, BINARY-DOUBLE.
3. `d`: by value, BINARY-DOUBLE UNSIGNED.
4. `terms`: by reference, a table of BINARY-DOUBLE (output).
5. `terms_len`: by value, BINARY-DOUBLE UNSIGNED.
6. `out_k`: by reference, one item of BINARY-DOUBLE UNSIGNED (output).
7. `out_period`: by reference, one item of BINARY-DOUBLE UNSIGNED (output).
8. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `p`: abs(p) <= 2^20. `q`: Nonzero; abs(q) <= 2^20; divides d - p*p. `d`: Nonsquare; at most 2^40. `terms`: May be empty or short.
- **Result:** n: whole number, prefix length; period: whole number, repeating length; terms: list of whole numbers, prefix then period, including the integer part, truncated to capacity. Unused entries remain unchanged. All entries have no unit.
- **It fails when:** invalid_input: square or large d, invalid p or q, or q does not divide d - p*p; correct those values.

### pell_negative

**In plain words:** Finds the smallest positive whole-number solution of x times x minus n times y times y equal to minus 1. Some values of n have no solution.

Call: `CALL "rm_expmath_pell_negative" USING ... RETURNING status`. Arguments in order:

1. `n`: by value, BINARY-DOUBLE UNSIGNED.
2. `out_x`: by reference, one item of BINARY-DOUBLE UNSIGNED (output).
3. `out_y`: by reference, one item of BINARY-DOUBLE UNSIGNED (output).
4. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.
- **It fails when:** invalid_input: n is square; choose nonsquare n. no_value: the period is even or a coordinate overflows; choose another n or a wider external method.

### pell_nth

**In plain words:** Finds a later positive Pell solution. Use k to choose which power of the smallest solution you need.

Call: `CALL "rm_expmath_pell_nth" USING ... RETURNING status`. Arguments in order:

1. `n`: by value, BINARY-DOUBLE UNSIGNED.
2. `k`: by value, BINARY-LONG UNSIGNED.
3. `out_x`: by reference, one item of BINARY-DOUBLE UNSIGNED (output).
4. `out_y`: by reference, one item of BINARY-DOUBLE UNSIGNED (output).
5. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1. `k`: 1 through 2^32 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.
- **It fails when:** invalid_input: square n or k is zero; choose nonsquare n and positive k. no_value: a coordinate overflows; reduce k or choose another n.

### pell_general

**In plain words:** Finds primitive representatives for x times x minus n times y times y equal to c. Primitive means that x and y have no common factor above 1.

Call: `CALL "rm_expmath_pell_general" USING ... RETURNING status`. Arguments in order:

1. `n`: by value, BINARY-DOUBLE UNSIGNED.
2. `c`: by value, BINARY-DOUBLE.
3. `out`: by reference, a table of BINARY-DOUBLE UNSIGNED (output).
4. `out_len`: by value, BINARY-DOUBLE UNSIGNED.
5. `out_count`: by reference, one item of BINARY-DOUBLE UNSIGNED (output).
6. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1. `c`: 0 < c*c < n. `out`: Storage for solution pairs. It may be empty or short.
- **Result:** count: whole number, full count of primitive pairs; out: list of coordinate pairs, up to the output capacity; each pair has whole-number x and y coordinates. Unused pairs remain unchanged. All entries have no unit.
- **It fails when:** invalid_input: square n or c fails 0 < c*c < n; correct n or c. no_value: the fundamental solution or an intermediate value overflows; choose smaller inputs.

### pell_general_next

**In plain words:** Advances one solution of a generalized Pell equation to the next solution in its class. The new solution has the same value of x times x minus n times y times y.

Call: `CALL "rm_expmath_pell_general_next" USING ... RETURNING status`. Arguments in order:

1. `n`: by value, BINARY-DOUBLE UNSIGNED.
2. `x`: by value, BINARY-DOUBLE UNSIGNED.
3. `y`: by value, BINARY-DOUBLE UNSIGNED.
4. `out_x`: by reference, one item of BINARY-DOUBLE UNSIGNED (output).
5. `out_y`: by reference, one item of BINARY-DOUBLE UNSIGNED (output).
6. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `n`: Nonsquare; 2 through 2^64 - 1. `x`: 0 through 2^64 - 1; residual and primitivity are not checked. `y`: 1 through 2^64 - 1.
- **Result:** x and y: whole numbers, solution coordinates. All entries have no unit.
- **It fails when:** invalid_input: square n or y is zero; use nonsquare n and positive y. no_value: the fundamental solution or successor overflows; choose smaller inputs.

### farey_neighbors

**In plain words:** Finds the fractions on each side of a reduced fraction in a Farey sequence. This sequence contains all reduced fractions with a bottom number at most n.

Call: `CALL "rm_expmath_farey_neighbors" USING ... RETURNING status`. Arguments in order:

1. `p`: by value, BINARY-DOUBLE.
2. `q`: by value, BINARY-LONG UNSIGNED.
3. `n`: by value, BINARY-LONG UNSIGNED.
4. `left_num`: by reference, one item of BINARY-DOUBLE (output).
5. `left_den`: by reference, one item of BINARY-LONG UNSIGNED (output).
6. `right_num`: by reference, one item of BINARY-DOUBLE (output).
7. `right_den`: by reference, one item of BINARY-LONG UNSIGNED (output).
8. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `p`: abs(p) <= 2^31; coprime to q. `q`: 1 through 2^31. `n`: q through 2^31.
- **Result:** p1: whole number and q1: whole number, left numerator and denominator; p2: whole number and q2: whole number, right numerator and denominator. All entries have no unit.
- **It fails when:** invalid_input: bounds fail or p and q are not coprime; reduce the fraction and correct the bounds.

### simplest_between

**In plain words:** Finds a fraction strictly between two fractions with the smallest possible bottom number. Use it to choose a simple value inside an open interval.

Call: `CALL "rm_expmath_simplest_between" USING ... RETURNING status`. Arguments in order:

1. `p1`: by value, BINARY-DOUBLE.
2. `q1`: by value, BINARY-LONG UNSIGNED.
3. `p2`: by value, BINARY-DOUBLE.
4. `q2`: by value, BINARY-LONG UNSIGNED.
5. `out_p`: by reference, one item of BINARY-DOUBLE (output).
6. `out_q`: by reference, one item of BINARY-LONG UNSIGNED (output).
7. `detail`: the group `RM-DETAIL` of `RMDETAIL.cpy`, by reference, last argument.

- **Inputs:** `p1`: abs(p1) <= 2^31; coprime to q1. `q1`: 1 through 2^31. `p2`: abs(p2) <= 2^31; coprime to q2; p1/q1 < p2/q2. `q2`: 1 through 2^31.
- **Result:** p and q: whole numbers, numerator and positive denominator. All entries have no unit.
- **It fails when:** invalid_input: bounds fail, fractions are not reduced or endpoints are not ordered; reduce and order them.

Not in this language: batch_kernel, pade_eval_batch, series_reciprocal_batch

The batch functions work on many inputs in one call and the C library does not export them, so this page has no section for them.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-expmath/blob/main/CHANGELOG.md).

- **Next release:** a user page for COBOL, a test of the 13 integer, series and Pell functions against the reference data, and a gate step that runs the tests of this folder.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-expmath/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
