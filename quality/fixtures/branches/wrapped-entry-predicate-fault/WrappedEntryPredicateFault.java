public final class WrappedEntryPredicateFault {
    private static final RuntimeException failure = new IllegalStateException("selected mark");
    private static final StringBuilder events = new StringBuilder();
    private static int throwAt;

    static void mark(int number) {
        if (events.length() != 0) {
            events.append('/');
        }
        events.append(number);
        if (number == throwAt) {
            throw failure;
        }
    }

    public static int evaluate(int first, int second) {
        mark(0);
        int value = first ^ second;
        int carry = second;
        if (value >= 0) {
            mark(1);
            value *= 3;
            if (value > -1) {
                mark(8);
                value = carry;
                mark(9);
                carry -= 1;
                mark(12);
            } else {
                mark(2);
                value = 2;
                mark(3);
                value = -1 - value;
                if (carry >= -4) {
                    mark(4);
                    return value * 11 + carry;
                }
            }
        } else {
            mark(4);
            if (carry >= -4) {
                return value * 11 + carry;
            }
        }
        mark(10);
        carry = -3 - carry;
        if (carry >= 0) {
            mark(11);
            value = carry;
        }
        return value * 11 + carry;
    }

    public static void main(String[] args) {
        int first = Integer.parseInt(args[0]);
        int second = Integer.parseInt(args[1]);
        throwAt = Integer.parseInt(args[2]);
        String outcome;
        try {
            outcome = Integer.toString(evaluate(first, second));
        } catch (RuntimeException thrown) {
            outcome = thrown == failure ? "same-fault" : "different-fault";
        }
        System.out.printf("%s,%s%n", outcome, events);
    }
}
