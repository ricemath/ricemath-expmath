package com.ricemath.expmath;

/** An unchecked C error with a copy of every detail field. */
public final class ExpmathException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** Native error kinds. */
    public enum Kind {
        /** Success. */ OK,
        /** Invalid input. */ INVALID_INPUT,
        /** No result within the method's limits. */ NO_VALUE,
        /** Null pointer. */ NULL_POINTER,
        /** Native panic. */ PANIC,
        /** Unknown error. */ UNKNOWN_ERROR
    }
    /** Decoded error kind. */ public final Kind kind;
    /** Zero-based C argument position, or -1. */ public final int position;
    /** Numeric field validity bits. */ public final int set;
    /** Expected unsigned integer, valid when bit 1 is set. */ public final long expected;
    /** Found unsigned integer, valid when bit 2 is set. */ public final long found;
    /** Unsigned index, valid when bit 4 is set. */ public final long index;
    /** Expected value, valid when bit 8 is set. */ public final double expectedValue;
    /** Found value, valid when bit 16 is set. */ public final double foundValue;
    /** Core argument name. */ public final String field;
    /** Reason for the error. */ public final String reason;

    ExpmathException(int code, int set, long expected, long found, long index,
                     double expectedValue, double foundValue, String field, String reason) {
        super(Native.kind(code) + ": " + field + ": " + reason);
        this.kind = Native.kind(code);
        this.position = code >= 256 ? (code >>> 8) - 1 : -1;
        this.set = set;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
        this.field = field;
        this.reason = reason;
    }
}
