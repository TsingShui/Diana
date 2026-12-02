public final class ConstantGuardLocal {
    private static final IllegalStateException FAILURE = new IllegalStateException("recording failure");
    private static final StringBuilder EVENTS = new StringBuilder();
    private static int failAt;

    static void mark(int event) {
        if (EVENTS.length() != 0) {
            EVENTS.append('/');
        }
        EVENTS.append(event);
        if (event == failAt) {
            throw FAILURE;
        }
    }

    public static int evaluate(int input, int incomingCarry) {
        mark(0);
        int carry = 0;
        if (input >= 0) {
            mark(1);
            if (carry == -1) {
                mark(2);
                input = -input;
                if (input != 0) {
                    mark(3);
                }
            }
        }
        mark(4);
        return input * 11 + carry;
    }

    public static void main(String[] args) {
        int input = Integer.parseInt(args[0]);
        int incomingCarry = Integer.parseInt(args[1]);
        failAt = Integer.parseInt(args[2]);
        String outcome;
        try {
            outcome = Integer.toString(evaluate(input, incomingCarry));
        } catch (Throwable fault) {
            outcome = fault == FAILURE ? "same-fault" : "different-fault";
        }
        System.out.println(outcome + "," + EVENTS);
    }
}
