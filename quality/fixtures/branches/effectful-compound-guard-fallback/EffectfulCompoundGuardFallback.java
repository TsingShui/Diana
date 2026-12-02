public final class EffectfulCompoundGuardFallback {
    private static final IllegalStateException FAILURE = new IllegalStateException("recording failure");
    private static final StringBuilder EVENTS = new StringBuilder();
    private static int failAt;

    private static void record(String event, int point) {
        if (EVENTS.length() != 0) {
            EVENTS.append('/');
        }
        EVENTS.append(event);
        if (point == failAt) {
            throw FAILURE;
        }
    }

    static void mark(int event) {
        record(Integer.toString(event), event);
    }

    static boolean allow(int option) {
        record("allow(" + option + ")", 10);
        return option > 0;
    }

    public static int evaluate(int input, int option) {
        mark(0);
        int carry = -3;
        if (input < 4) {
            mark(7);
            carry *= 3;
            if (input == 1) {
                mark(9);
            }
        } else {
            mark(1);
            input -= carry;
            if (allow(option) || carry != -1) {
                mark(4);
                input = -3 - input;
                if (carry < 1) {
                    mark(8);
                    carry = 0;
                }
            }
            mark(9);
        }
        return input * 11 + carry;
    }

    public static void main(String[] args) {
        int input = Integer.parseInt(args[0]);
        int option = Integer.parseInt(args[1]);
        failAt = Integer.parseInt(args[2]);
        String outcome;
        try {
            outcome = Integer.toString(evaluate(input, option));
        } catch (Throwable fault) {
            outcome = fault == FAILURE ? "same-fault" : "different-fault";
        }
        System.out.println(outcome + "," + EVENTS);
    }
}
