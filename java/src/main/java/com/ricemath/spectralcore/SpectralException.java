package com.ricemath.spectralcore;

/** A bad input to the library. It carries the error kind, the argument name and a short reason. */
public final class SpectralException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The kind of an error. */
    public enum Kind {
        /** An argument breaks an input rule. */
        INVALID_INPUT,
        /** A slice has the wrong length. */
        LENGTH,
        /** A result does not fit. */
        OVERFLOW,
        /** A pointer is null and its length is not 0. */
        NULL_POINTER,
        /** Any other failure. */
        INTERNAL;

        static Kind fromCode(int code) {
            return switch (code) {
                case 1 -> INVALID_INPUT;
                case 2 -> LENGTH;
                case 3 -> OVERFLOW;
                case 4 -> NULL_POINTER;
                default -> INTERNAL;
            };
        }
    }

    /** The kind of the error. */
    private final Kind kind;
    /** The name of the argument. */
    private final String argument;
    /** The short reason. */
    private final String reason;

    /**
     * Make an error.
     *
     * @param kind the kind of the error
     * @param argument the name of the argument
     * @param reason a short text
     */
    public SpectralException(Kind kind, String argument, String reason) {
        super(kind + ": " + argument + ": " + reason);
        this.kind = kind;
        this.argument = argument;
        this.reason = reason;
    }

    /**
     * The kind of the error.
     *
     * @return the kind
     */
    public Kind kind() {
        return kind;
    }

    /**
     * The name of the argument that the library rejected.
     *
     * @return the argument name
     */
    public String argument() {
        return argument;
    }

    /**
     * The short reason.
     *
     * @return the reason
     */
    public String reason() {
        return reason;
    }
}
