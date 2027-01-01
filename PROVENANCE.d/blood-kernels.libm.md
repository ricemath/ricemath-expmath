| libm Rust math kernels | 0.2.16 (Cargo.lock) | MIT, retained Sun/FreeBSD notices | src/math/{k_cos,k_cosf,exp,k_expo2,expf,k_expo2f,k_sin,k_sinf,k_tan,k_tanf}.rs | private native Blood translations and locked plain Rust replay |
| libm scaling helpers | 0.2.16 (Cargo.lock) | MIT | src/math/scalbn.rs | private scaling dependencies of exp and expf |
| libm generic scaling | 0.2.16 (Cargo.lock) | MIT | src/math/generic/scalbn.rs | exp scaling operation order |
| libm Rust reduction and inverse trigonometric functions | 0.2.16 (Cargo.lock) | MIT, retained Sun/FreeBSD notices | src/math/{rem_pio2_large,rem_pio2,rem_pio2f,acos,acosf,asin,asinf}.rs; src/math/generic/floor.rs | private native Blood translations and locked plain Rust replay |

The Blood translations retain the source notices of Sun Microsystems and the FreeBSD msun origins. The locked crate is MIT licensed; source was read directly offline. The Rust library algorithms remain independently written.
