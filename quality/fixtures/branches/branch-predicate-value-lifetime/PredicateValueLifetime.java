public final class PredicateValueLifetime {
    private static int trace;
    private static int faultAt;
    private static IllegalStateException failure;

    private static void mark(int digit) {
        trace = trace * 10 + digit;
        if (digit == faultAt) {
            throw failure;
        }
    }

    public static int route(int a, int b) {
        mark(0);
        int value = a ^ b;
        boolean direct = value < -4;
        if (!direct) {
            mark(1);
            value--;
        }
        if (direct || b == 0) {
            mark(2);
        }
        mark(3);
        return value * 11 + b;
    }

    public static void main(String[] args) {
        trace = 7;
        faultAt = Integer.parseInt(args[2]);
        failure = new IllegalStateException("supplied");
        String outcome;
        try {
            int value = route(Integer.parseInt(args[0]), Integer.parseInt(args[1]));
            outcome = Integer.toString(value);
        } catch (Throwable thrown) {
            outcome = thrown == failure ? "same-fault" : "different-fault";
        }
        System.out.printf("%s,%d%n", outcome, trace);
    }
}
