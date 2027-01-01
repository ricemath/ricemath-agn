// The tests of the Kotlin package. Usage: TestMain coverage|replay|errors|page
// Each test throws an exception when it fails.

package com.ricemath.agn.kotlin

import com.ricemath.agn.AgnException
import com.ricemath.agn.Measured
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs

private const val TOLERANCE = 1e-12
private val SUFFIXES = listOf("_with", "_u", "_propagate", "_budget", "_batch")

private fun check(condition: Boolean, message: () -> String) {
    if (!condition) throw IllegalStateException(message())
}

private fun root(): Path {
    val path = Path.of(System.getProperty("ricemath.root") ?: ".").toAbsolutePath().normalize()
    check(Files.isRegularFile(path.resolve("capi/include/ricemath_agn.h"))) { "the root is not $path" }
    return path
}

private fun read(path: Path): String = Files.readString(path)

/** The names of the functions of the C headers, read when the test runs. */
private fun headerNames(root: Path): List<String> {
    val names = mutableListOf<String>()
    Files.newDirectoryStream(root.resolve("capi/include"), "*.h").use { stream ->
        for (file in stream.sortedBy { it.toString() }) {
            names += Regex("""int32_t rm_agn_(\w+)\(""").findAll(read(file)).map { it.groupValues[1] }
        }
    }
    return names
}

private fun suffixOf(name: String, names: List<String>): String =
    SUFFIXES.lastOrNull { name.endsWith(it) && name.removeSuffix(it) in names } ?: ""

private fun declared(sources: String, name: String): Boolean =
    sources.contains("Agn.$name(") || sources.contains("AgnArrays.$name(")

/** The functions that have no call in the sources, no line in the file and no Settings call. */
private fun missing(
    names: List<String>,
    sources: String,
    settings: String,
    left: Map<String, String>,
): List<String> {
    check(names.isNotEmpty()) { "no function found in the C headers" }
    val found = mutableListOf<String>()
    for (name in names) {
        val reason = left[name]
        val named = reason != null && reason.length >= 15
        val covered = when {
            name.startsWith("settings_") -> settings.contains("\"$name\"") || named
            suffixOf(name, names) == "_with" -> true
            else -> declared(sources, name) || named
        }
        if (!covered) found += name
    }
    return found
}

private fun coverage() {
    val root = root()
    val names = headerNames(root)
    val sources = Files.newDirectoryStream(
        root.resolve("kotlin/src/main/kotlin/com/ricemath/agn/kotlin"), "*.kt",
    ).use { s -> s.joinToString("\n") { read(it) } }
    val settings = read(root.resolve("java/src/com/ricemath/agn/Settings.java"))
    val left = read(root.resolve("kotlin/not-in-this-package.tsv")).lines().filter { it.isNotBlank() }
        .associate { it.substringBefore('\t') to it.substringAfter('\t') }
    val gone = missing(names, sources, settings, left)
    check(gone.isEmpty()) { "not in the Kotlin package and not in not-in-this-package.tsv: $gone" }
    // A copy of the sources without one function: the test must fail and name the function.
    val first = names.first { !it.startsWith("settings_") && declared(sources, it) }
    val without = sources.replace("Agn.$first(", "Agn.${first}_removed(")
    check(first in missing(names, without, settings, left)) { "the test does not name the removed function $first" }
    println("coverage: ${names.size} functions of the C headers, ${left.size} named in not-in-this-package.tsv")
}

private fun column(header: List<String>, vararg names: String): Int =
    names.map { header.indexOf(it) }.firstOrNull { it >= 0 } ?: -1

private fun close(got: Double, want: Double, where: String) {
    val scale = if (want == 0.0) 1.0 else abs(want)
    check(abs(got - want) <= TOLERANCE * scale) { "$where: got $got, want $want" }
}

/** Runs one row; returns the name of the function when the row was replayed. */
private fun row(fields: List<String>, cols: List<Int>, where: String): String? {
    val (fc, sc, ac, vc) = cols
    val args = fields[ac].split(";").map { it.toDoubleOrNull() ?: return null }.toDoubleArray()
    val key = fields[sc]
    for (entry in plainTable) {
        if (entry.name != fields[fc] || entry.count != args.size || entry.keyed == (key == "-")) continue
        try {
            close(entry.call(key, args), fields[vc].toDouble(), "$where ${entry.name}")
        } catch (e: AgnException) {
            if (entry.keyed && e.kind() == "UnknownSet") return null
            throw e
        }
        return entry.name
    }
    return null
}

private fun replay() {
    val root = root()
    val replayed = mutableMapOf<String, Int>()
    var rows = 0
    Files.newDirectoryStream(root.resolve("tests/data"), "*.tsv").use { stream ->
        for (file in stream.sortedBy { it.toString() }) {
            val lines = read(file).split("\n")
            val header = lines[0].split("\t")
            val cols = listOf(
                column(header, "function"), column(header, "set"),
                column(header, "args", "inputs", "arguments"), column(header, "value"),
            )
            if (cols.any { it < 0 }) continue
            val before = rows
            for ((i, line) in lines.withIndex().drop(1)) {
                val fields = line.split("\t")
                if (fields.size <= cols.max()) continue
                val name = row(fields, cols, "${file.fileName}:${i + 1}") ?: continue
                replayed.merge(name, 1, Int::plus)
                rows++
            }
            check(rows > before) { "${file.fileName}: no row replayed" }
        }
    }
    check(rows > 100) { "only $rows rows replayed" }
    for (entry in plainTable.filter { it.name !in replayed }) {
        println("no replay data: ${entry.name} (reason: no row of tests/data has this function with a plain call)")
    }
    println("float: no float form in the C library, so the data has no float rows; all rows are double")
    println("replay: $rows rows replayed, ${replayed.size} functions, relative tolerance $TOLERANCE")
}

private fun expectError(kind: String, argument: String?, call: () -> Unit) {
    try {
        call()
    } catch (e: AgnException) {
        check(e.kind() == kind) { "kind ${e.kind()}, want $kind" }
        check(argument == null || e.argument() == argument) { "argument ${e.argument()}, want $argument" }
        return
    }
    throw IllegalStateException("no error of kind $kind")
}

private fun errors() {
    expectError("OutOfRange", "luminosity_bol_erg_s") { eddington_ratio(-1.0, 1.0e8) }
    expectError("OutOfRange", null) { eddington_ratio(Double.NaN, 1.0e8) }
    expectError("BadStdDev", null) { eddington_ratio_u(Measured(1.0e45, -1.0), Measured(1.0e8, 0.0)) }
    // Named arguments give the same number as positional arguments; the process goes on after an error.
    val a = eddington_ratio(1.0e45, 1.0e8)
    val b = eddington_ratio(mass_msun = 1.0e8, luminosity_bol_erg_s = 1.0e45)
    check(a == b) { "named $b, positional $a" }
    val u = eddington_ratio_u(Measured(1.0e45, 1.0e44), Measured(1.0e8, 1.0e7))
    check(u.value == a && u.stdDev > 0.0 && u.warning == null) { "uncertain form: $u" }
    println("errors: ok")
}

private fun page() {
    val root = root()
    val text = read(root.resolve("kotlin/README.md"))
    check(!text.lines().any { it.trim() == "<!-- package: in preparation -->" }) { "the page is in preparation" }
    val examples = Regex("```kotlin\n.*?```\n\n```output\n.*?```", RegexOption.DOT_MATCHES_ALL).findAll(text).count()
    check(examples >= 3) { "the page has $examples examples with output" }
    val names = headerNames(root)
    val omitted = read(root.resolve("kotlin/not-in-this-package.tsv")).lines().filter { it.isNotBlank() }
        .associate { it.substringBefore('\t') to it.substringAfter('\t') }
    val lost = names.filter { suffixOf(it, names) in listOf("", "_batch") }.filter { name ->
        val numeric = listOf("_f32", "_ratio", "_i64").any { name.endsWith(it) && name.dropLast(it.length) in names }
        val linked = numeric && text.contains("](not-in-this-package.tsv)") &&
            omitted[name] == "the forms of this language come with its own task"
        !linked && !text.contains("`$name`") && !text.contains("`$name(")
    }
    check(lost.isEmpty()) { "not in the table of the page: $lost" }
    println("page: ok, $examples examples with output, ${names.size} functions in the table")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("usage: TestMain coverage|replay|errors|page")
    }
}
