' Tests of the Visual Basic calls of the C# assembly.
' Arguments: the path of tests/fixtures/values.tsv and the path of vb/README.md.
' The exit code is not zero when a test fails.
Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.SpectralCore

Module Program
    Private ReadOnly Eps As Double = Math.BitIncrement(1.0) - 1.0

    Private Function Nums(s As String) As Double()
        If s.Length = 0 Then Return New Double() {}
        Return s.Split(","c).Select(Function(p) Double.Parse(p, CultureInfo.InvariantCulture)).ToArray()
    End Function

    Private Function Narrow(d As Double()) As Single()
        Return d.Select(Function(v) CSng(v)).ToArray()
    End Function

    Private Function Widen(f As Single()) As Double()
        Return f.Select(Function(v) CDbl(v)).ToArray()
    End Function

    Private Sub Near(got As Double(), want As Double(), eps As Double, scale As Double, what As String)
        If got.Length <> want.Length Then
            Throw New InvalidOperationException(what & ": length " & got.Length & " <> " & want.Length)
        End If
        Dim limit As Double = eps * Program.Eps * scale
        For i As Integer = 0 To got.Length - 1
            If Not (Math.Abs(got(i) - want(i)) <= limit) Then
                Throw New InvalidOperationException(what & ": " & got(i) & " <> " & want(i))
            End If
        Next
    End Sub

    Private Function Replay(lines As String()) As Dictionary(Of String, Integer)
        Dim counts As New Dictionary(Of String, Integer)
        For Each line As String In lines
            If line.Length = 0 OrElse line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function" & vbTab, StringComparison.Ordinal) Then Continue For
            Dim f As String() = line.Split(vbTab(0))
            Dim a As String() = f(1).Split(";"c)
            Dim want As Double() = Nums(f(3))
            Dim scale As Double = 1.0
            If f(4).Length > 0 Then scale = Double.Parse(f(4), CultureInfo.InvariantCulture)
            Select Case f(0)
                Case "dft"
                    Dim x As Double() = Nums(a(2))
                    Dim dir As Direction = CType([Enum].Parse(GetType(Direction), a(0), True), Direction)
                    Dim nrm As Norm = CType([Enum].Parse(GetType(Norm), a(1), True), Norm)
                    ' Form: array of numbers.
                    Near(SpectralCore.Fft(x, dir, nrm), want, 16, scale, "fft")
                    ' Form: Single.
                    Near(Widen(SpectralCore.Fft(Narrow(x), dir, nrm)), want, 16 * 1.0E+8, scale, "fft single")
                Case "dft_u"
                    ' Form: measured number with a standard deviation.
                    Dim sd As Double() = Nums(a(1))
                    Dim dir As Direction = CType([Enum].Parse(GetType(Direction), a(0), True), Direction)
                    Dim got As Double() = SpectralCore.DftDirectU(New Double(sd.Length - 1) {}, sd, dir).Variance
                    If dir = Direction.Inverse Then
                        Dim n As Double = sd.Length / 2.0
                        For i As Integer = 0 To got.Length - 1
                            got(i) *= n * n
                        Next
                    End If
                    Near(got, want, 16, scale, "dft_direct_u")
                Case "next_fast_len"
                    ' Form: numbers only.
                    Dim got As Long = SpectralCore.NextFastLen(Long.Parse(a(0), CultureInfo.InvariantCulture))
                    If got <> CLng(want(0)) Then Throw New InvalidOperationException("next_fast_len " & a(0) & ": " & got)
                Case "polar"
                    ' Form: structure.
                    Dim v As Double() = Nums(f(1).Replace(";"c, ","c))
                    Dim p As PolarValue = SpectralCore.Polar(v(0), v(1), v(2), v(3), v(4))
                    Dim g As Double() = {p.Amplitude, p.AmplitudeStdDev, p.Phase, p.PhaseStdDev}
                    For i As Integer = 0 To 3
                        If Not (Math.Abs(g(i) - want(i)) <= 1.0E-14 * (1 + Math.Abs(want(i)))) Then
                            Throw New InvalidOperationException("polar " & g(i) & " <> " & want(i))
                        End If
                    Next
                Case Else
                    Continue For
            End Select
            counts(f(0)) = If(counts.ContainsKey(f(0)), counts(f(0)), 0) + 1
        Next
        Return counts
    End Function

    Private Sub Errors()
        Dim caught As SpectralCoreException = Nothing
        Try
            SpectralCore.FftU(New Double() {1, 0, 2, 0}, New Double() {-1.0, -1.0})
        Catch e As SpectralCoreException
            caught = e
        End Try
        If caught Is Nothing Then Throw New InvalidOperationException("no error for a negative std_dev")
        If caught.Kind <> ErrorKind.InvalidInput OrElse caught.Argument <> "std_dev" OrElse caught.Reason.Length = 0 Then
            Throw New InvalidOperationException("wrong error " & caught.Message)
        End If
        ' The library still works after the error.
        Near(SpectralCore.Fft(New Double() {1, 0, 2, 0, 3, 0, 4, 0}), New Double() {10, 0, -2, 2, -2, 0, -2, -2}, 4, 10, "after error")
    End Sub

    ' Each function name in the table of the page is a method of the assembly.
    Private Sub Page(path As String)
        Dim names As New HashSet(Of String)(GetType(SpectralCore).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim section As String = File.ReadAllText(path).Split(New String() {vbLf & "## Functions"}, StringSplitOptions.None)(1)
        Dim found As Integer = 0
        For Each line As String In section.Split(vbLf(0))
            If Not line.StartsWith("| `", StringComparison.Ordinal) Then Continue For
            Dim cell As String = line.Split("|"c)(1)
            For Each m As Match In Regex.Matches(cell, "`(\w+)`")
                If Not names.Contains(m.Groups(1).Value) Then
                    Throw New InvalidOperationException("the page names a function that the assembly lacks: " & m.Groups(1).Value)
                End If
                found += 1
            Next
        Next
        If found < 20 Then Throw New InvalidOperationException("too few function names on the page: " & found)
    End Sub

    Function Main(args As String()) As Integer
        Try
            Dim lines As String() = File.ReadAllLines(args(0))
            Dim counts As Dictionary(Of String, Integer) = Replay(lines)
            For Each form As String In New String() {"dft", "dft_u", "next_fast_len", "polar"}
                If Not counts.ContainsKey(form) OrElse counts(form) = 0 Then
                    Throw New InvalidOperationException("no fixture row replayed for " & form)
                End If
            Next
            Errors()
            Page(args(1))
            Console.WriteLine("vb tests ok: " & counts.Values.Sum() & " rows")
            Return 0
        Catch e As Exception
            Console.Error.WriteLine("FAIL: " & e.ToString())
            Return 1
        End Try
    End Function
End Module
