Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports RiceMath.Expmath

Module Program
    Private Sub Require(ByVal condition As Boolean, ByVal message As String)
        If Not condition Then
            Throw New InvalidOperationException(message)
        End If
    End Sub

    Private Function Bits(ByVal value As Long) As String
        Return value.ToString("x16", CultureInfo.InvariantCulture)
    End Function

    Private Function Dbl(ByVal value As Double) As String
        Return Bits(BitConverter.DoubleToInt64Bits(value))
    End Function

    ' Reinterpret the 64 bits without an overflow check.
    Private Function Unsigned(ByVal value As Long) As ULong
        Return BitConverter.ToUInt64(BitConverter.GetBytes(value), 0)
    End Function

    Private Function Signed(ByVal value As ULong) As Long
        Return BitConverter.ToInt64(BitConverter.GetBytes(value), 0)
    End Function

    Private Function Whole(ByVal value As Double) As UInteger
        Dim n As Long = If(Double.IsFinite(value) AndAlso Math.Abs(value) < 9.0E+18, CLng(Math.Truncate(value)), 0L)
        Return CUInt(n And &HFFFFFFFFL)
    End Function

    ' Visual Basic calls of three forms. Each returns the output bits, as the C# replay writes them.
    Private Function Run(ByVal fn As Integer, ByVal single32 As Boolean, ByVal raw() As Long) As String
        Dim a(raw.Length - 1) As Double
        For j As Integer = 0 To raw.Length - 1
            a(j) = BitConverter.Int64BitsToDouble(raw(j))
        Next
        Select Case fn
            Case 17 ' numbers only
                Dim s As PellSolution = Expmath.Pell(Unsigned(raw(0)))
                Return Bits(Signed(s.X)) & "," & Bits(Signed(s.Y))
            Case 2 ' array, Double and Single
                If single32 Then
                    Return Dbl(CDbl(Expmath.CfValueF32(raw)))
                End If
                Return Dbl(Expmath.CfValue(raw))
            Case 25 ' record, Double and Single
                Dim f As Rational
                If single32 Then
                    f = Expmath.BestRational(CSng(a(0)), Whole(a(1)))
                Else
                    f = Expmath.BestRational(a(0), Whole(a(1)))
                End If
                Return Bits(f.P) & "," & Dbl(CDbl(f.Q))
            Case Else
                Throw New InvalidOperationException("function " & fn.ToString(CultureInfo.InvariantCulture))
        End Select
    End Function

    ' Decode the hex fields of a data row into the raw 64-bit input values.
    Private Function Inputs(ByVal fn As Integer, ByVal field As String) As Long()
        If field = "-" Then
            Return New Long() {}
        End If
        Dim parts() As String = field.Split(","c)
        Dim raw(parts.Length - 1) As Long
        For j As Integer = 0 To parts.Length - 1
            raw(j) = Long.Parse(parts(j), NumberStyles.HexNumber, CultureInfo.InvariantCulture)
        Next
        Return raw
    End Function

    ' Given the native results of the C# replay, when Visual Basic calls three forms, then the bits agree.
    Private Function Replay(ByVal path As String) As Integer
        Dim count As Integer = 0
        Dim errors As Integer = 0
        Dim forms As New HashSet(Of Integer)()
        For Each line As String In File.ReadLines(path)
            If Not line.StartsWith("R" & vbTab, StringComparison.Ordinal) Then
                Continue For
            End If
            Dim c() As String = line.Split(vbTab(0))
            Dim fn As Integer = Integer.Parse(c(2), CultureInfo.InvariantCulture)
            If fn <> 17 AndAlso fn <> 2 AndAlso fn <> 25 Then
                Continue For
            End If
            Dim raw() As Long = Inputs(fn, c(4))
            Dim status As Integer = Integer.Parse(c(6), CultureInfo.InvariantCulture)
            Dim single32 As Boolean = (c(1) = "f32")
            Try
                Dim actual As String = Run(fn, single32, raw)
                Require(status = 0, "expected an error: " & c(3))
                Require(actual = If(c(5) = "-", "", c(5)), "bits differ at " & c(3) & ": " & actual & " " & c(5))
            Catch failure As ExpmathException
                Require(status <> 0, "unexpected " & failure.Message & " at " & c(3))
                Require(CInt(failure.Kind) = (status And 255), "kind at " & c(3))
                Require(If(failure.Field.Length = 0, "-", failure.Field) = c(7), "field at " & c(3))
                Require(failure.Reason.Length > 0, "reason at " & c(3))
                errors += 1
            End Try
            forms.Add(fn)
            count += 1
        Next
        Require(forms.Count = 3, "a form has no row")
        Require(errors > 0, "no rejected row")
        Return count
    End Function

    ' Given a rejected input, when Visual Basic calls the function, then the exception has the kind and the field.
    Private Sub Rejected()
        Try
            Expmath.BestRational(Double.NaN, 113UI)
            Throw New InvalidOperationException("no exception")
        Catch failure As ExpmathException
            Require(failure.Kind = ErrorKind.InvalidInput, "kind " & failure.Kind.ToString())
            Require(failure.Field = "x", "field " & failure.Field)
            Require(failure.Reason.Length > 0, "reason")
        End Try
        Require(Expmath.Constant(0) > 3.14, "the process still works")
    End Sub

    ' Given the page, when its table is read, then each function name on it exists in the assembly.
    Private Function PageNames(ByVal path As String) As Integer
        Dim known As New HashSet(Of String)()
        For Each m As MethodInfo In GetType(Expmath).GetMethods(BindingFlags.Public Or BindingFlags.Static)
            known.Add(m.Name)
        Next
        Dim count As Integer = 0
        For Each line As String In File.ReadLines(path)
            If Not line.StartsWith("| `", StringComparison.Ordinal) Then
                Continue For
            End If
            Dim name As String = line.Substring(3, line.IndexOf("("c) - 3)
            Require(known.Contains(name), "the page names a function that the assembly lacks: " & name)
            count += 1
        Next
        Require(count > 0, "the page has no function table")
        Return count
    End Function

    Function Main(ByVal args() As String) As Integer
        If args.Length < 2 Then
            Console.Error.WriteLine("usage: Tests replay.tsv page.md")
            Return 2
        End If
        Try
            Rejected()
            Console.WriteLine("rejected input: ok")
            Console.WriteLine("replay rows: " & Replay(args(0)).ToString(CultureInfo.InvariantCulture))
            Console.WriteLine("page functions: " & PageNames(args(1)).ToString(CultureInfo.InvariantCulture))
        Catch failure As InvalidOperationException
            Console.Error.WriteLine("FAIL: " & failure.Message)
            Return 1
        End Try
        Return 0
    End Function
End Module
