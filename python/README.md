# pyrmathexpmath

Python package of [ricemath-expmath](https://github.com/ricemath/ricemath-expmath-rust): continued
fractions, rational approximations, Pell equations, Pade approximants, PSLQ integer relations and LLL
lattice reduction at f32 and f64. The wheel holds the C library of the crate and calls it with `ctypes`;
it has no runtime dependency.

```sh
pip install pyrmathexpmath
```

```python
import pyrmathexpmath
```

Licence: MIT OR Apache-2.0.
