public final class PathGuardEffectJoin {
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
        int carry = -1;
        if (input <= 4) {
            mark(1);
            carry *= 2;
        } else {
            mark(8);
            mark(10);
        }
        mark(11);
        mark(12);
        mark(13);
        return -11 + carry;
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
