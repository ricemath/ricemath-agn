Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text
Imports System.Text.RegularExpressions
Imports Ricemath.Agn

Namespace Tests
    ' Visual Basic calls the C# assembly. One test for each form of a function.
    Public Module Program
        Private failed As Integer
        Private passed As Integer
        Private ReadOnly Root As String = FindRoot()

        Public Function Main() As Integer
            Run("numbers only: replay of tests/data", AddressOf ReplayNumbers)
            Run("measured numbers with a standard deviation", AddressOf ReplayUncertain)
            Run("array: batch call", AddressOf ReplayBatch)
            Run("structure: the result record", AddressOf ResultRecord)
            Run("rejected input: exception kind and argument", AddressOf Rejected)
            Run("function names of the page exist in the assembly", AddressOf PageNames)
            Run("page example", AddressOf PageExample)
            Console.WriteLine(passed & " passed, " & failed & " failed")
            Return If(failed = 0, 0, 1)
        End Function

        Private Sub Run(name As String, body As Action)
            Try
                body()
                passed += 1
                Console.WriteLine("ok   " & name)
            Catch e As Exception
                failed += 1
                Console.WriteLine("FAIL " & name & ": " & e.Message)
            End Try
        End Sub

        Private Sub Check(ok As Boolean, message As String)
            If Not ok Then Throw New InvalidOperationException(message)
        End Sub

        Private Function FindRoot() As String
            Dim d As DirectoryInfo = New DirectoryInfo(AppContext.BaseDirectory)
            While d IsNot Nothing AndAlso Not File.Exists(Path.Combine(d.FullName, "capi", "include", "ricemath_agn.h"))
                d = d.Parent
            End While
            If d Is Nothing Then Throw New InvalidOperationException("repository root not found")
            Return d.FullName
        End Function

        Private Function Num(s As String) As Double
            Return Double.Parse(s, NumberStyles.Float, CultureInfo.InvariantCulture)
        End Function

        ' Rows of a data file: the function name, the settings column (or "-") and the inputs and value.
        Private Function Rows(file As String, fn As String, settingsOk As String) As List(Of String())
            Dim lines As String() = IO.File.ReadAllLines(Path.Combine(Root, "tests", "data", file))
            Dim h As List(Of String) = lines(0).Split(ControlChars.Tab).ToList()
            Dim cf As Integer = h.IndexOf("function")
            Dim cs As Integer = h.IndexOf("settings")
            Dim result As New List(Of String())
            For Each line As String In lines.Skip(1)
                Dim f As String() = line.Split(ControlChars.Tab)
                If f(cf) = fn AndAlso (cs < 0 OrElse f(cs) = settingsOk) Then result.Add(f)
            Next
            Return result
        End Function

        Private Function Near(got As Double, want As Double, tol As Double) As Boolean
            Return Math.Abs(got - want) <= tol * Math.Max(1.0, Math.Abs(want))
        End Function

        Private Sub ReplayNumbers()
            Dim n As Integer = 0
            ' lf.tsv: columns function, arguments, value
            For Each f As String() In Rows("lf.tsv", "double_power_law_per_dex", "-")
                Dim a As Double() = f(1).Split(";"c).Select(AddressOf Num).ToArray()
                Dim got As Double = Agn.DoublePowerLawPerDex(a(0), a(1), a(2), a(3), a(4))
                Check(Near(got, Num(f(2)), 0.000000000001), "double_power_law_per_dex(" & f(1) & "): " & got.ToString("R", CultureInfo.InvariantCulture))
                n += 1
            Next
            ' eddington.tsv: settings 1;0.1;0.1 are the defaults
            For Each f As String() In Rows("eddington.tsv", "eddington_ratio", "1;0.1;0.1")
                Dim a As Double() = f(3).Split(";"c).Select(AddressOf Num).ToArray()
                Dim got As Double = Agn.EddingtonRatio(a(0), a(1))
                Check(Near(got, Num(f(4)), 0.000000000001), "eddington_ratio(" & f(3) & "): " & got.ToString("R", CultureInfo.InvariantCulture))
                n += 1
            Next
            Check(n >= 4, "too few rows: " & n)
        End Sub

        Private Sub ReplayUncertain()
            Dim n As Integer = 0
            For Each f As String() In Rows("eddington.tsv", "eddington_ratio", "1;0.1;0.1")
                Dim a As Double() = f(3).Split(";"c).Select(AddressOf Num).ToArray()
                Dim g As Double() = f(5).Split(";"c).Select(AddressOf Num).ToArray()
                Dim s1 As Double = a(0) * 0.1
                Dim s2 As Double = a(1) * 0.1
                Dim u As Uncertain = Agn.EddingtonRatioU(New Measured(a(0), s1), New Measured(a(1), s2))
                Dim want As Double = Math.Sqrt((g(0) * s1) ^ 2 + (g(1) * s2) ^ 2)
                Check(Near(u.Value, Num(f(4)), 0.000000000001), "value " & u.Value.ToString("R", CultureInfo.InvariantCulture))
                Check(Math.Abs(u.StdDev - want) <= 0.000000001 * want, "standard deviation " & u.StdDev.ToString("R", CultureInfo.InvariantCulture) & " != " & want.ToString("R", CultureInfo.InvariantCulture))
                n += 1
            Next
            Check(n >= 4, "too few rows: " & n)
            Dim e As Uncertain = Agn.EddingtonRatioU(New Measured(1.0E+46, 0.0), New Measured(1.0E+8, 0.0))
            Check(e.StdDev = 0.0 AndAlso e.Warning = WarningKind.None, "exact inputs give no standard deviation")
        End Sub

        Private Sub ReplayBatch()
            Dim l As Double() = New Double() {1.0E+46, 3.0E+44, 1.0E+40}
            Dim m As Double() = New Double() {1.0E+8, 5.0E+7, 1000.0}
            Dim got As Double() = Agn.EddingtonRatioBatch(l, m)
            Check(got.Length = 3, "length")
            For i As Integer = 0 To 2
                Check(got(i) = Agn.EddingtonRatio(l(i), m(i)), "batch value " & i)
            Next
            Check(Near(got(1), 0.0477302216602033296, 0.000000000001), "batch row d17")
        End Sub

        Private Sub ResultRecord()
            Dim u As Uncertain = Agn.EddingtonRatioU(New Measured(1.0E+46, 2.0E+45), New Measured(1.0E+8, 1.0E+7))
            Dim same As Uncertain = Agn.EddingtonRatioU(New Measured(1.0E+46, 2.0E+45), New Measured(1.0E+8, 1.0E+7))
            Check(u.Equals(same), "records are equal")
            Check(u.StdDev > 0.0, "standard deviation")
            Dim b As Budget = Agn.HbetaLogRadiusLightDaysBudget(New Measured(1.0E+44, 1.0E+43))
            Check(b.Total >= 0.0 AndAlso b.Value = Agn.HbetaLogRadiusLightDays(1.0E+44), "budget record")
        End Sub

        Private Sub Rejected()
            Dim caught As AgnException = Nothing
            Try
                Agn.EddingtonRatio(-1.0, 1.0E+8)
            Catch e As AgnException
                caught = e
            End Try
            Check(caught IsNot Nothing, "no exception")
            Check(caught.Kind = "OutOfRange" AndAlso caught.Argument = "luminosity_bol_erg_s", caught.Kind & " " & caught.Argument)
            Dim bad As AgnException = Nothing
            Try
                Agn.EddingtonRatioU(New Measured(1.0E+46, -1.0), New Measured(1.0E+8, 0.0))
            Catch e As AgnException
                bad = e
            End Try
            Check(bad IsNot Nothing AndAlso bad.Kind = "BadStdDev", "BadStdDev")
        End Sub

        Private Function Page() As String
            Return IO.File.ReadAllText(Path.Combine(Root, "vb", "README.md"), Encoding.UTF8).Replace(vbCrLf, vbLf)
        End Function

        Private Sub PageNames()
            Dim text As String = Page()
            Dim m As Match = Regex.Match(text, "<!-- functions:start -->(.*?)<!-- functions:end -->", RegexOptions.Singleline)
            Check(m.Success, "no function table on the page")
            Dim have As New HashSet(Of String)(GetType(Agn).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(x) x.Name))
            Dim n As Integer = 0
            For Each c As Match In Regex.Matches(m.Groups(1).Value, "^\| `Agn\.(\w+)", RegexOptions.Multiline)
                Check(have.Contains(c.Groups(1).Value), "not in the assembly: " & c.Groups(1).Value)
                n += 1
            Next
            Check(n >= 5, "too few functions on the page: " & n)
        End Sub

        Private Sub PageExample()
            Dim text As String = Page()
            Dim code As String = IO.File.ReadAllText(Path.Combine(Root, "vb", "example", "Program.vb"), Encoding.UTF8).Replace(vbCrLf, vbLf)
            Check(text.Contains("```vb" & vbLf & code & "```"), "the example code on the page is not vb/example/Program.vb")
            Dim m As Match = Regex.Match(text, "```output" & vbLf & "(.*?)```", RegexOptions.Singleline)
            Check(m.Success, "no output block on the page")
            Dim old As TextWriter = Console.Out
            Dim sw As New StringWriter()
            sw.NewLine = vbLf
            Console.SetOut(sw)
            Try
                Example.Program.Main()
            Finally
                Console.SetOut(old)
            End Try
            Check(sw.ToString() = m.Groups(1).Value, "output differs:" & vbLf & sw.ToString() & "---" & vbLf & m.Groups(1).Value)
        End Sub
    End Module
End Namespace
