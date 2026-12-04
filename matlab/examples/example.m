% Typical calls through the MATLAB/Octave namespace.
% Copyright (c) 2026 Kevin J. Rice
pi_value = ricemath.expmath.constant(0);
fprintf('pi: %.12g\n', pi_value);
fraction = ricemath.expmath.best_rational(pi_value, 1000);
fprintf('rational: %.12g/%.12g\n', double(fraction.out_p), double(fraction.out_q));
solution = ricemath.expmath.pell(61);
fprintf('pell: %.12g %.12g\n', double(solution.out_x), double(solution.out_y));
approximation = ricemath.expmath.pade([1, 1, 0.5], 2, 2);
fprintf('pade numerator: %.12g %.12g\n', approximation.num);
fprintf('pade denominator: %.12g %.12g\n', approximation.den);
polynomial = ricemath.expmath.find_poly(2, 10, 100, 2);
fprintf('polynomial: %.12g %.12g\n', double(polynomial));
[unused, err] = ricemath.expmath.pell(4);
fprintf('error: %.12g %s %s: %s\n', double(err.status), err.kind_name, err.field, err.reason);
