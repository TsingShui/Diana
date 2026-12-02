public final class PathGuardNestedReassignedValue {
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
        int carry = incomingCarry - 3;
        if (carry < 0) {
            mark(1);
            input += 3;
            if (input >= 4) {
                mark(2);
                carry -= input;
            }
        }
        mark(3);
        carry = 1 - carry;
        mark(4);
        if (input < 0) {
            mark(5);
        }
        return input * 11 + carry;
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
