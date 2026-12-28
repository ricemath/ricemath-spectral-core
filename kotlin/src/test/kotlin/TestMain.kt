import com.ricemath.spectralcore.kotlin.Axis
import com.ricemath.spectralcore.kotlin.Direction
import com.ricemath.spectralcore.kotlin.ErrorKind
import com.ricemath.spectralcore.kotlin.Kind
import com.ricemath.spectralcore.kotlin.Norm
import com.ricemath.spectralcore.kotlin.Order
import com.ricemath.spectralcore.kotlin.SpectralException
import com.ricemath.spectralcore.kotlin.dftDirect
import com.ricemath.spectralcore.kotlin.dftDirectU
import com.ricemath.spectralcore.kotlin.fft
import com.ricemath.spectralcore.kotlin.fftU
import com.ricemath.spectralcore.kotlin.fftfreq
import com.ricemath.spectralcore.kotlin.fftn
import com.ricemath.spectralcore.kotlin.hartley
import com.ricemath.spectralcore.kotlin.nextFastLen
import com.ricemath.spectralcore.kotlin.polar
import com.ricemath.spectralcore.kotlin.realTransform
import com.ricemath.spectralcore.kotlin.rfft
import com.ricemath.spectralcore.kotlin.rfftfreq
import com.ricemath.spectralcore.kotlin.rfftn
import com.ricemath.spectralcore.kotlin.transformAxes
import com.ricemath.spectralcore.kotlin.walshHadamard
import java.io.File
import java.util.Locale

private val EPS = Math.ulp(1.0)

private fun fail(message: String): Nothing = throw AssertionError(message)

private fun nums(s: String): DoubleArray = if (s.isEmpty()) DoubleArray(0) else s.split(",").map { it.toDouble() }.toDoubleArray()

private fun ints(s: String): IntArray = nums(s).map { it.toInt() }.toIntArray()

private fun near(got: DoubleArray, want: DoubleArray, eps: Double, scale: Double, what: String) {
    if (got.size != want.size) fail("$what: length ${got.size} != ${want.size}")
    val limit = eps * EPS * scale
    for (i in got.indices) {
        if (Math.abs(got[i] - want[i]) > limit) fail("$what: ${got[i]} != ${want[i]}")
    }
}

private fun widen(f: FloatArray): DoubleArray = DoubleArray(f.size) { f[it].toDouble() }

private fun enumName(s: String) = s.uppercase(Locale.ROOT)

private fun dir(s: String) = Direction.valueOf(enumName(s))

private fun norm(s: String) = Norm.valueOf(enumName(s))

private fun kind(s: String) = Kind.valueOf(enumName(s))

/** The C function names of the header, found when the test runs. */
private fun headerNames(root: String): Set<String> {
    val header = File("$root/capi/include/ricemath_spectral_core.h").readText()
    return Regex("rm_spectralcore_(\\w+)\\(").findAll(header).map { it.groupValues[1] }.toSortedSet()
}

private fun lowerCamel(n: String): String {
    val p = n.split("_")
    return p[0] + p.drop(1).joinToString("") { it.replaceFirstChar { c -> c.uppercase() } }
}

private fun coverage(root: String) {
    val names = headerNames(root)
    if (names.isEmpty()) fail("header parse failed: no function found")
    val tsv = File("$root/kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }.associate {
        val p = it.split("\t")
        if (p.size != 2 || p[1].isBlank()) fail("bad line in not-in-this-package.tsv: $it")
        p[0] to p[1]
    }
    for (n in tsv.keys) if (n !in names) fail("not-in-this-package.tsv names $n, which is not in the headers")
    val methods = Class.forName("com.ricemath.spectralcore.kotlin.SpectralCoreKt").methods
    val missing = mutableListOf<String>()
    for (name in names) {
        if (name in tsv) continue
        val f32 = name.endsWith("_f32")
        val base = if (f32) name.removeSuffix("_f32") else name
        val u = base.endsWith("_u")
        val k = lowerCamel(if (u) base.removeSuffix("_u") else base) + if (u) "U" else ""
        val found = methods.any { m ->
            m.name == k && (name == "next_fast_len" ||
                m.parameterTypes.any { it == FloatArray::class.java || it == Float::class.javaPrimitiveType } == f32)
        }
        if (!found) missing.add("$name (Kotlin name $k)")
    }
    if (missing.isNotEmpty()) fail("no Kotlin call and no line in not-in-this-package.tsv for: " + missing.joinToString(", "))
    println("coverage ok: ${names.size - tsv.size} wrapped, ${tsv.size} in not-in-this-package.tsv")
}

private fun replay(root: String) {
    val lines = File("$root/tests/fixtures/values.tsv").readLines()
    val seen = sortedSetOf<String>()
    var count = 0
    for (line in lines) {
        if (line.isEmpty() || line.startsWith("#") || line.startsWith("function\t")) continue
        val f = line.split("\t")
        val a = f[1].split(";")
        val want = nums(f[3])
        val scale = if (f[4].isEmpty()) 1.0 else f[4].toDouble()
        when (f[0]) {
            "dft" -> {
                val x = nums(a[2])
                near(dftDirect(x, dir(a[0]), norm(a[1])), want, 8.0, scale, "dftDirect")
                near(fft(x, dir(a[0]), norm(a[1])), want, 16.0, scale, "fft")
                val xf = FloatArray(x.size) { x[it].toFloat() }
                near(widen(fft(xf, dir(a[0]), norm(a[1]))), want, 16 * 1.0e8, scale, "fft float")
                seen.addAll(listOf("dft_direct", "fft", "fft_f32"))
            }
            "rfft" -> { near(rfft(nums(a[0]), Norm.BACKWARD), want, 16.0, scale, "rfft"); seen.add("rfft") }
            "real_transform" -> {
                near(realTransform(nums(a[1]), kind(a[0]), Norm.BACKWARD), want, 48.0, scale, "realTransform")
                seen.add("real_transform")
            }
            "fftn" -> {
                near(fftn(nums(a[2]), ints(a[0]), ints(a[1]), Direction.FORWARD, Norm.BACKWARD), want, 16.0, scale, "fftn")
                seen.add("fftn")
            }
            "mixed" -> {
                val kinds = a[1].split(",").map { Axis.valueOf(enumName(it)) }.toTypedArray()
                near(transformAxes(nums(a[2]), ints(a[0]), kinds, Norm.BACKWARD), want, 16.0, scale, "transformAxes")
                seen.add("transform_axes")
            }
            "dft_u" -> {
                val sd = nums(a[1])
                val got = dftDirectU(DoubleArray(sd.size), sd, dir(a[0]), Norm.BACKWARD).variance
                if (dir(a[0]) == Direction.INVERSE) {
                    val n = sd.size / 2.0
                    for (i in got.indices) got[i] *= n * n
                }
                near(got, want, 16.0, scale, "dftDirectU")
                seen.add("dft_direct_u")
            }
            "fftfreq" -> { near(fftfreq(a[0].toInt(), a[1].toDouble()), want, 0.0, 1.0, "fftfreq"); seen.add("fftfreq") }
            "rfftfreq" -> { near(rfftfreq(a[0].toInt(), a[1].toDouble()), want, 0.0, 1.0, "rfftfreq"); seen.add("rfftfreq") }
            "next_fast_len" -> {
                val got = nextFastLen(a[0].toLong())
                if (got != want[0].toLong()) fail("nextFastLen ${a[0]}: $got")
                seen.add("next_fast_len")
            }
            "polar" -> {
                val v = nums(f[1].replace(';', ','))
                val p = polar(v[0], v[1], v[2], v[3], v[4])
                val got = doubleArrayOf(p.amplitude, p.amplitudeStdDev, p.phase, p.phaseStdDev)
                for (i in 0 until 4) {
                    if (Math.abs(got[i] - want[i]) > 1e-14 * (1 + Math.abs(want[i]))) fail("polar ${got[i]} != ${want[i]}")
                }
                seen.add("polar")
            }
            else -> fail("unknown fixture function ${f[0]}")
        }
        count++
    }
    if (count < 200) fail("too few rows: $count")
    // Same checks as the examples of the Java page, for functions with no rows.
    near(walshHadamard(doubleArrayOf(1.0, 0.0, 0.0, 0.0), Order.NATURAL, Norm.BACKWARD), doubleArrayOf(1.0, 1.0, 1.0, 1.0), 0.0, 1.0, "walshHadamard")
    near(hartley(doubleArrayOf(1.0, 0.0, 0.0, 0.0), Norm.BACKWARD), doubleArrayOf(1.0, 1.0, 1.0, 1.0), 4.0, 1.0, "hartley")
    near(rfftn(doubleArrayOf(1.0, 2.0, 3.0, 4.0), intArrayOf(2, 2), intArrayOf(0, 1), Norm.BACKWARD),
        doubleArrayOf(10.0, 0.0, -2.0, 0.0, -4.0, 0.0, 0.0, 0.0), 4.0, 10.0, "rfftn")
    val none = headerNames(root).filter { it !in seen }
    println("replay ok: $count rows")
    println("no replay data in tests/fixtures/values.tsv (not a failure; three examples check some of them): " + none.joinToString(", "))
}

private fun errors() {
    try {
        fftU(doubleArrayOf(1.0, 0.0, 2.0, 0.0), doubleArrayOf(-1.0, -1.0))
        fail("no error for a negative stdDev")
    } catch (e: SpectralException) {
        if (e.kind() != ErrorKind.INVALID_INPUT || e.argument() != "std_dev" || e.reason().isEmpty()) fail("wrong error ${e.message}")
    }
    try {
        polar(0.0, 0.0, 1.0, 1.0)
        fail("no error for a zero value")
    } catch (e: SpectralException) {
        if (e.kind() != ErrorKind.INVALID_INPUT || e.argument() != "value") fail("wrong error ${e.message}")
    }
    try {
        fft(DoubleArray(3))
        fail("no error for an odd length")
    } catch (e: SpectralException) {
        if (e.kind() != ErrorKind.LENGTH) fail("wrong error ${e.message}")
    }
    println("errors ok")
}

private fun page(root: String) {
    val page = File("$root/kotlin/README.md").readText()
    if (page.contains("<!-- package: in preparation -->")) fail("the page still says the package is in preparation")
    val names = headerNames(root)
    val tsv = File("$root/kotlin/not-in-this-package.tsv").readLines().filter { it.isNotBlank() }.map { it.split("\t")[0] }
    for (n in tsv) if (!page.contains("`$n`")) fail("the page has no line for $n")
    val methods = Class.forName("com.ricemath.spectralcore.kotlin.SpectralCoreKt").declaredMethods.filter { java.lang.reflect.Modifier.isPublic(it.modifiers) }.map { it.name }.filter { !it.contains('$') }.toSortedSet()
    for (m in methods) if (!page.contains("`$m`")) fail("the page has no line for $m")
    if (names.isEmpty()) fail("no function in the headers")
    for (h in listOf("## Install", "## Example", "## Errors", "## Release notes")) if (!page.contains(h)) fail("the page has no $h")
    println("page ok: ${methods.size} functions on the page")
}

fun main(args: Array<String>) {
    val root = if (args.size > 1) args[1] else "."
    when (args.firstOrNull()) {
        "coverage" -> coverage(root)
        "replay" -> replay(root)
        "errors" -> errors()
        "page" -> page(root)
        else -> fail("test name: coverage, replay, errors or page")
    }
}
