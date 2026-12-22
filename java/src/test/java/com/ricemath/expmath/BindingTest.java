package com.ricemath.expmath;

/** Executable binding contract tests. */
public final class BindingTest {
    private BindingTest() {}
    /** Run the contract tests.
     * @param args unused
     */
    public static void main(String[] args) {
        if (Expmath.bestRational(Math.PI, 113).p() != 355) {
            throw new AssertionError("bestRational");
        }
        System.out.println("Java binding contract passed");
    }
}
