public final class SharedPredicateLifetimes {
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
        int value = a;
        boolean direct = value == 1;
        boolean enterShared = direct;
        if (!direct) {
            mark(1);
            if (value != 0) {
                mark(2);
                value -= 3;
                enterShared = b >= -1;
            }
        }
        if (enterShared) {
            mark(3);
        }
        mark(4);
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
