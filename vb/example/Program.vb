Imports System
Imports System.Globalization
Imports Ricemath.Agn

Namespace Example
    Public Module Program
        Public Sub Main()
            Dim ratio As Double = Agn.EddingtonRatio(1.0E+46, 1.0E+8)
            Console.WriteLine("Eddington ratio: " & ratio.ToString("G6", CultureInfo.InvariantCulture))

            Dim u As Uncertain = Agn.EddingtonRatioU(New Measured(1.0E+46, 2.0E+45), New Measured(1.0E+8, 1.0E+7))
            Console.WriteLine("With uncertainty: " & u.Value.ToString("G6", CultureInfo.InvariantCulture) &
                              " +- " & u.StdDev.ToString("G3", CultureInfo.InvariantCulture))

            Try
                Agn.EddingtonRatio(-1.0, 1.0E+8)
            Catch e As AgnException
                Console.WriteLine("Error kind: " & e.Kind & ", argument: " & e.Argument)
            End Try
        End Sub
    End Module
End Namespace
