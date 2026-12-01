public final class ResetEffects {
    static final StringBuilder trace = new StringBuilder();
    static int stateFault;
    static int argumentFault;

    private static void record(int event, int value) {
        if (trace.length() != 0) trace.append(',');
        trace.append(event).append(':').append(value);
        if (event == stateFault) throw new IllegalStateException("state-" + event);
        if (event == argumentFault) throw new IllegalArgumentException("argument-" + event);
    }

    public static int mark(int event, int value) {
        record(event, value);
        return value;
    }

    public static boolean test(int event, boolean value) {
        record(event, value ? 1 : 0);
        return value;
    }
}
