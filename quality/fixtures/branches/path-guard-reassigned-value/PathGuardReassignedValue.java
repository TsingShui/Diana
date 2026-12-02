public final class PathGuardReassignedValue {
    private static final IllegalStateException FAILURE = new IllegalStateException("recording failure");
    private static final StringBuilder MARKS = new StringBuilder();
    private static int failAt;

    static void mark(int event) {
        if (MARKS.length() != 0) {
            MARKS.append('/');
        }
        MARKS.append(event);
        if (event == failAt) {
            throw FAILURE;
        }
    }

    public static int evaluate(int input, int incomingCarry) {
        mark(0);
        int carry = incomingCarry - input;
        if (carry < -1) {
            mark(1);
            mark(5);
            mark(13);
            return carry + 1;
        }

        mark(4);
        carry ^= input;
        mark(9);
        if (input < 0) {
            mark(11);
            carry = -3;
        } else {
            mark(10);
            if (input != 4) {
                return input * 11 + carry;
            }
        }

        mark(12);
        input = -input;
        mark(13);
        return input * 11 + (carry + 1);
    }

    public static void main(String[] args) {
        int input = Integer.parseInt(args[0]);
        int incomingCarry = Integer.parseInt(args[1]);
        failAt = Integer.parseInt(args[2]);
        String result;
        try {
            result = Integer.toString(evaluate(input, incomingCarry));
        } catch (Throwable fault) {
            result = fault == FAILURE ? "same-fault" : "different-fault";
        }
        System.out.println(result + "," + MARKS);
    }
}
