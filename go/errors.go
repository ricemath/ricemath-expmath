package expmath

import "errors"

// ErrInvalidInput identifies invalid arguments.
var ErrInvalidInput = errors.New("invalid input")

// ErrNoValue identifies valid inputs for which no result is available.
var ErrNoValue = errors.New("no value")

// InvalidInputError describes an invalid argument.
type InvalidInputError struct{ Name, Reason string }

// Error returns the Rust error's display text.
func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError describes why valid inputs have no result.
type NoValueError struct{ Reason string }

// Error returns the Rust error's display text.
func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }
