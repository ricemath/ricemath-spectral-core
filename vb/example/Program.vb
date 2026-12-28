Imports System
Imports RiceMath.SpectralCore

Module Example
    Sub Main()
        Dim x As Double() = {1, 0, 2, 0, 3, 0, 4, 0}
        Dim sd As Double() = {0.5, 0.5}
        Dim r As ComplexU = SpectralCore.FftU(x, sd)
        For i As Integer = 0 To 3
            Console.WriteLine("y[{0}] = {1:F3}{2:+0.000;-0.000}i, variance {3:F3} {4:F3} {5:F3}", i, r.Value(2 * i), r.Value(2 * i + 1), r.Variance(3 * i), r.Variance(3 * i + 1), r.Variance(3 * i + 2))
        Next
        Try
            SpectralCore.FftU(x, New Double() {-1.0, -1.0})
        Catch e As SpectralCoreException
            Console.WriteLine("{0} {1} {2}", e.Kind, e.Argument, e.Reason)
        End Try
    End Sub
End Module
