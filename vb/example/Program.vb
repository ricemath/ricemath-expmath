Imports RiceMath.Expmath

Module Example
    Sub Main()
        Dim fraction As Rational = Expmath.BestRational(Math.PI, 113UI)
        Console.WriteLine("{0}/{1}", fraction.P, fraction.Q)
        Dim solution As PellSolution = Expmath.Pell(2UL)
        Console.WriteLine("{0}, {1}", solution.X, solution.Y)
        Dim value As Double = Expmath.CfValue(New Long() {3L, 7L, 15L, 1L})
        Console.WriteLine(value.ToString("F6", Globalization.CultureInfo.InvariantCulture))
        Try
            Expmath.BestRational(Double.NaN, 113UI)
        Catch failure As ExpmathException
            Console.WriteLine("{0}: {1}", failure.Kind, failure.Field)
        End Try
    End Sub
End Module
