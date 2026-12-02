public final class CompoundGuardFallback {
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
        if (input < 4) {
            mark(7);
            if (input == 1) {
                mark(9);
            }
            return input * 11 - 9;
        }

        mark(1);
        int adjusted = input + 3;
        mark(4);
        int result = -3 - adjusted;
        mark(8);
        mark(9);
        return result * 11;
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
