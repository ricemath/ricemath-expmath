import com.ricemath.expmath.ExpmathException
import com.ricemath.expmath.kotlin.Constant
import com.ricemath.expmath.kotlin.Expmath
import java.io.File

private const val WRAPPER = "kotlin/src/main/kotlin/com/ricemath/expmath/kotlin/Expmath.kt"
private const val HEADER = "capi/include/ricemath_expmath.h"
private const val TSV = "kotlin/not-in-this-package.tsv"
private const val PAGE = "kotlin/README.md"
private val REPLAY = System.getProperty("ricemath.expmath.replay", "target/kotlin/replay.tsv")

private fun require(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

private fun camel(name: String): String {
    val out = StringBuilder()
    var up = false
    for (c in name) {
        if (c == '_') up = true else { out.append(if (up) c.uppercaseChar() else c); up = false }
    }
    return out.toString()
}

/** Header functions: C name without the prefix, and whether it takes a float argument. */
private fun headerFunctions(header: String): List<Pair<String, Boolean>> =
    Regex("^[A-Za-z_][\\w \\t*]*?\\brm_expmath_(\\w+)\\(([^;]*)\\);", RegexOption.MULTILINE)
        .findAll(header).map { it.groupValues[1] to it.groupValues[2].contains("float ") }.toList()

private fun kotlinName(name: String, floats: Boolean): String =
    camel(name.removeSuffix("_f32")) + if (name.endsWith("_f32") && !floats) "F32" else ""

/** Names of header functions that have no call in the wrapper and no line in the table. */
private fun uncovered(header: String, wrapper: String, tsv: String): List<String> {
    val listed = tsv.lines().filter { it.isNotBlank() && !it.startsWith("#") }.map { it.substringBefore('\t') }.toSet()
    return headerFunctions(header).filter { (name, floats) ->
        val call = "J." + kotlinName(name, floats) + "("
        !wrapper.contains(call) && "rm_expmath_$name" !in listed && name !in listed
    }.map { "rm_expmath_" + it.first }
}

private fun coverage() {
    val header = File(HEADER).readText()
    val found = headerFunctions(header)
    require(found.isNotEmpty(), "no function found in $HEADER")
    val wrapper = File(WRAPPER).readText()
    val tsv = File(TSV).takeIf { it.exists() }?.readText() ?: ""
    val missing = uncovered(header, wrapper, tsv)
    require(missing.isEmpty(), "no Kotlin call and no line in $TSV for: $missing")
    // A function with no wrapper and no reason must fail and be named.
    val extra = header + "\nint32_t rm_expmath_zz_probe_batch(double x);\n"
    require(uncovered(extra, wrapper, tsv) == listOf("rm_expmath_zz_probe_batch"), "coverage does not name a missing function")
    println("coverage passed: ${found.size} header functions")
}

private val NAMES = listOf(
    "cf_terms", "convergents", "cf_value", "lll_reduce", "hermite_normal_form", "smith_normal_form",
    "integer_kernel", "solve_integer", "pade", "pade_eval", "series_reciprocal", "series_exp", "series_log",
    "pslq", "find_poly", "identify_linear", "sqrt_cf", "pell", "quadratic_cf", "pell_negative", "pell_nth",
    "pell_general", "pell_general_next", "farey_neighbors", "simplest_between", "best_rational", "rational_within"
)
private val INPUT_KINDS = listOf(
    "dd", "i", "i", "di", "di", "ddi", "ddi", "dddi", "d", "d", "d", "d", "d", "idd", "didd", "didd", "id",
    "i", "iiid", "i", "id", "iid", "i", "idd", "idid", "dd", "dd"
)
private val OUTPUT_KINDS = listOf(
    "dd", "", "d", "d", "d", "d", "d", "", "", "d", "", "", "", "d", "", "", "id", "ii", "dd", "ii", "ii", "d",
    "ii", "idid", "id", "id", "id"
)
private val BUFFERS = listOf(
    listOf(1), listOf(1, 2), listOf(), listOf(0), listOf(0), listOf(2, 0), listOf(2), listOf(3), listOf(1, 2),
    listOf(), listOf(1), listOf(1), listOf(1), listOf(3), listOf(3), listOf(4), listOf(1), listOf(), listOf(3),
    listOf(), listOf(), listOf(2), listOf(), listOf(), listOf(), listOf(), listOf()
)
private val C_POSITIONS = listOf(
    listOf(0, 1), listOf(0, 2, 4), listOf(0), listOf(0, 2), listOf(0, 2), listOf(0, 2, 3), listOf(0, 2, 3),
    listOf(0, 2, 3, 5), listOf(0, 2, 4, 6), listOf(0, 2, 4), listOf(0, 2), listOf(0, 2), listOf(0, 2),
    listOf(0, 2, 3, 4), listOf(0, 1, 2, 3), listOf(0, 1, 3, 4, 5), listOf(0, 1), listOf(0), listOf(0, 1, 2, 3),
    listOf(0), listOf(0, 1), listOf(0, 1, 2), listOf(0, 1, 2), listOf(0, 1, 2), listOf(0, 1, 2, 3), listOf(0, 1),
    listOf(0, 1)
)

private fun bits(value: Any, kind: Char): String {
    val raw: Long = when {
        value is Boolean -> (if (value) 1.0 else 0.0).toRawBits()
        kind == 'i' -> (value as Number).toLong()
        else -> (value as Number).toDouble().toRawBits()
    }
    return "%016x".format(raw)
}

/** One replay call through the Kotlin layer: scalar results, then the filled buffers. */
private fun call(n: Int, a: List<Number>, f32: Boolean): List<Any> {
    fun l(i: Int) = a[i].toLong()
    fun d(i: Int) = a[i].toDouble()
    fun fl(i: Int) = a[i].toFloat()
    fun ia(s: Int, e: Int) = LongArray(e - s) { a[s + it].toLong() }
    fun da(s: Int, e: Int) = DoubleArray(e - s) { a[s + it].toDouble() }
    fun fa(s: Int, e: Int) = FloatArray(e - s) { a[s + it].toFloat() }
    val len = a.size
    val out = ArrayList<Any>()
    when (n) {
        0 -> { val t = LongArray(l(1).toInt()); val r = if (f32) Expmath.cfTerms(fl(0), t) else Expmath.cfTerms(d(0), t); out += listOf(r.n, r.complete, t) }
        1 -> { val t = ia(0, len); val p = LongArray(len); val q = LongArray(len); Expmath.convergents(t, p, q); out += listOf(p, q) }
        2 -> out += if (f32) Expmath.cfValueF32(ia(0, len)) else Expmath.cfValue(ia(0, len))
        3 -> { val b = ia(1, len); out += Expmath.lllReduce(b, l(0)); out += b }
        4 -> { val m = ia(1, len); out += if (f32) Expmath.hermiteNormalFormF32(m, l(0)) else Expmath.hermiteNormalForm(m, l(0)); out += m }
        5 -> { val m = ia(2, len); val g = LongArray(l(1).toInt()); out += if (f32) Expmath.smithNormalFormF32(m, l(0), g) else Expmath.smithNormalForm(m, l(0), g); out += g; out += m }
        6 -> { val m = ia(2, len); val k = LongArray(l(1).toInt()); out += if (f32) Expmath.integerKernelF32(m, l(0), k) else Expmath.integerKernel(m, l(0), k); out += k }
        7 -> {
            val rows = l(1).toInt()
            val m = ia(3, len - rows); val b = ia(len - rows, len); val x = LongArray(l(2).toInt())
            if (f32) Expmath.solveIntegerF32(m, l(0), b, x) else Expmath.solveInteger(m, l(0), b, x); out += x
        }
        8 -> {
            val nl = l(0).toInt(); val dl = l(1).toInt(); val wl = l(2).toInt()
            if (f32) { val nn = FloatArray(nl); val dd = FloatArray(dl); Expmath.pade(fa(3, len), nn, dd, FloatArray(wl)); out += listOf(nn, dd) }
            else { val nn = DoubleArray(nl); val dd = DoubleArray(dl); Expmath.pade(da(3, len), nn, dd, DoubleArray(wl)); out += listOf(nn, dd) }
        }
        9 -> {
            val k = l(1).toInt()
            out += if (f32) Expmath.padeEval(fa(2, 2 + k), fa(2 + k, len), fl(0)) else Expmath.padeEval(da(2, 2 + k), da(2 + k, len), d(0))
        }
        10, 11, 12 -> {
            if (f32) { val o = FloatArray(len); val f = fa(0, len); when (n) { 10 -> Expmath.seriesReciprocal(f, o); 11 -> Expmath.seriesExp(f, o); else -> Expmath.seriesLog(f, o) }; out += o }
            else { val o = DoubleArray(len); val f = da(0, len); when (n) { 10 -> Expmath.seriesReciprocal(f, o); 11 -> Expmath.seriesExp(f, o); else -> Expmath.seriesLog(f, o) }; out += o }
        }
        13 -> { val rel = LongArray(len - 2); out += if (f32) Expmath.pslq(fa(2, len), rel, l(0), l(1)) else Expmath.pslq(da(2, len), rel, l(0), l(1)); out += rel }
        14 -> { val c = LongArray(l(3).toInt()); if (f32) Expmath.findPoly(fl(0), c, l(1), l(2)) else Expmath.findPoly(d(0), c, l(1), l(2)); out += c }
        15 -> {
            val c = LongArray(len - 2)
            if (f32) Expmath.identifyLinear(fl(0), fa(3, len), c, l(1), l(2)) else Expmath.identifyLinear(d(0), da(3, len), c, l(1), l(2))
            out += c
        }
        16 -> { val t = LongArray(l(1).toInt()); val r = Expmath.sqrtCf(l(0), t); out += listOf(r.a0, r.period, t) }
        17 -> { val r = Expmath.pell(l(0)); out += listOf(r.x, r.y) }
        18 -> { val t = LongArray(l(3).toInt()); val r = if (f32) Expmath.quadraticCfF32(l(0), l(1), l(2), t) else Expmath.quadraticCf(l(0), l(1), l(2), t); out += listOf(r.k, r.period, t) }
        19 -> { val r = if (f32) Expmath.pellNegativeF32(l(0)) else Expmath.pellNegative(l(0)); out += listOf(r.x, r.y) }
        20 -> { val r = if (f32) Expmath.pellNthF32(l(0), l(1)) else Expmath.pellNth(l(0), l(1)); out += listOf(r.x, r.y) }
        21 -> { val o = LongArray(2 * l(2).toInt()); out += if (f32) Expmath.pellGeneralF32(l(0), l(1), o) else Expmath.pellGeneral(l(0), l(1), o); out += o }
        22 -> { val r = if (f32) Expmath.pellGeneralNextF32(l(0), l(1), l(2)) else Expmath.pellGeneralNext(l(0), l(1), l(2)); out += listOf(r.x, r.y) }
        23 -> { val r = if (f32) Expmath.fareyNeighborsF32(l(0), l(1), l(2)) else Expmath.fareyNeighbors(l(0), l(1), l(2)); out += listOf(r.leftNum, r.leftDen, r.rightNum, r.rightDen) }
        24 -> { val r = if (f32) Expmath.simplestBetweenF32(l(0), l(1), l(2), l(3)) else Expmath.simplestBetween(l(0), l(1), l(2), l(3)); out += listOf(r.p, r.q) }
        25 -> { val r = if (f32) Expmath.bestRational(fl(0), l(1)) else Expmath.bestRational(d(0), l(1)); out += listOf(r.p, r.q) }
        26 -> { val r = if (f32) Expmath.rationalWithin(fl(0), fl(1)) else Expmath.rationalWithin(d(0), d(1)); out += listOf(r.p, r.q) }
        else -> throw AssertionError("function number $n")
    }
    return out
}

/** Flatten scalars and arrays in order, as the Java replay compares them (scalars first, then buffers). */
private fun encode(n: Int, results: List<Any>): List<String> {
    val scalars = ArrayList<Any>()
    val arrays = ArrayList<Any>()
    for (r in results) if (r is LongArray || r is DoubleArray || r is FloatArray) arrays += r else scalars += r
    val kinds = OUTPUT_KINDS[n]
    require(scalars.size == kinds.length, "scalar count for function $n")
    val actual = ArrayList<String>()
    scalars.forEachIndexed { j, v -> actual += bits(v, kinds[j]) }
    // Buffers: the Java replay orders them by the BUFFERS table of the C argument position.
    val order = bufferOrder(n, arrays.size)
    for (i in order) when (val arr = arrays[i]) {
        is LongArray -> arr.forEach { actual += bits(it, 'i') }
        is DoubleArray -> arr.forEach { actual += bits(it, 'd') }
        is FloatArray -> arr.forEach { actual += bits(it.toDouble(), 'd') }
    }
    return actual
}

private fun bufferOrder(n: Int, count: Int): List<Int> = when {
    n == 5 -> listOf(0, 1).take(count).let { listOf(0, 1) } // diag then matrix, as BUFFERS {2,0}
    else -> (0 until count).toList()
}

private fun replayRow(line: String) {
    val c = line.split("\t")
    val n = c[2].toInt()
    val f32 = c[1] == "f32"
    val input = if (c[4] == "-") emptyList() else c[4].split(",")
    val decoded = input.mapIndexed { j, s ->
        val v = java.lang.Long.parseUnsignedLong(s, 16)
        val kinds = INPUT_KINDS[n]
        if (kinds[minOf(j, kinds.length - 1)] == 'i') v as Number else Double.fromBits(v) as Number
    }
    val status = c[6].toInt()
    try {
        val actual = encode(n, call(n, decoded, f32))
        require(status == 0, "expected error: $line")
        val expected = if (c[5] == "-") "" else c[5]
        require(actual.joinToString(",") == expected, "bits differ for ${c[3]}\n$actual\n$expected")
    } catch (e: ExpmathException) {
        require(status != 0, "unexpected $e for $line")
        require(Expmath.errorKind(status) == e.kind, "kind: $line")
        val position = if (status >= 256) C_POSITIONS[n][(status ushr 8) - 1] else -1
        require(e.position == position, "position: $line")
        require((e.field.ifEmpty { "-" }) == c[7], "field: $line")
        require(e.reason.isNotEmpty() && e.message!!.contains(e.kind.name), "error message")
    }
}

private fun replay() {
    val file = File(REPLAY)
    require(file.exists(), "replay data missing: $REPLAY")
    val covered = HashSet<Int>()
    var count = 0
    var ended = false
    val skipped = ArrayList<String>()
    for (line in file.readLines()) {
        require(!ended, "row after END")
        when {
            line.startsWith("END ") -> { require(count == line.substring(4).toInt(), "END count"); ended = true }
            line.startsWith("R\t") -> { replayRow(line); covered += line.split("\t")[2].toInt(); count++ }
            line.startsWith("S\t") -> {
                val name = line.split("\t")[2]
                if (name !in skipped) skipped += name
            }
            else -> throw AssertionError("unknown replay row")
        }
    }
    require(ended && covered.size == NAMES.size, "incomplete replay")
    for (name in skipped) println("no replay data in this test: $name (the row is a constant or a variable-buffer error case)")
    // Constants have bit-exact values: compare double and float with the double-double pair.
    for (k in Constant.values()) {
        val dd = Expmath.constantDd(k)
        require(Math.abs(dd.hi - Expmath.constant(k)) == 0.0, "constant $k")
        require(Expmath.constantF32(k) == Expmath.constant(k).toFloat(), "constant f32 $k")
    }
    println("replay passed: $count rows")
}

private fun errors() {
    try {
        Expmath.bestRational(Double.NaN, 113)
        throw AssertionError("no error for NaN")
    } catch (e: ExpmathException) {
        require(e.kind == ExpmathException.Kind.INVALID_INPUT && e.field == "x", "error fields: $e")
        require(e.position == 0, "position ${e.position}")
        require(e.reason.isNotEmpty(), "reason")
    }
    try {
        Expmath.pell(4)
        throw AssertionError("no error for a perfect square")
    } catch (e: ExpmathException) {
        require(e.kind == ExpmathException.Kind.INVALID_INPUT, "kind ${e.kind}")
    }
    require(Expmath.bestRational(Math.PI, 113) == com.ricemath.expmath.kotlin.Rational(355, 113), "355/113")
    require(Expmath.version().isNotEmpty(), "version")
    println("errors passed")
}

/** The code of the example and its output, taken from the page. */
private fun pageBlocks(text: String): Pair<String, String> {
    val code = Regex("```kotlin\\n(.*?)```", RegexOption.DOT_MATCHES_ALL).find(text)?.groupValues?.get(1)
    val out = Regex("\\nOutput:\\n\\n```text\\n(.*?)```", RegexOption.DOT_MATCHES_ALL).find(text)?.groupValues?.get(1)
    require(code != null && out != null, "page has no complete example with its output")
    return code!! to out!!
}

private fun page(args: List<String>) {
    val text = File(PAGE).readText()
    require(!text.lines().contains("<!-- package: in preparation -->"), "page still says in preparation")
    val (code, out) = pageBlocks(text)
    if (args.size >= 3) { // extract mode, used by the gate: write example and expected output
        File(args[1]).writeText(code); File(args[2]).writeText(out); return
    }
    val wrapper = File(WRAPPER).readText()
    val tsv = File(TSV).takeIf { it.exists() }?.readText() ?: ""
    val listed = tsv.lines().filter { it.isNotBlank() && !it.startsWith("#") }.map { it.substringBefore('\t') }
    for ((name, floats) in headerFunctions(File(HEADER).readText())) {
        val kn = kotlinName(name, floats)
        require(text.contains("`$kn(") || text.contains("`$kn`") || listed.any { it.endsWith(name) }, "page does not name $kn")
    }
    for (l in listed) require(text.contains(l.removePrefix("rm_expmath_")), "page does not name the missing function $l")
    require(wrapper.isNotEmpty(), "wrapper")
    require(text.contains("## Release notes"), "release notes")
    println("page passed")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page(args.toList())
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
}
