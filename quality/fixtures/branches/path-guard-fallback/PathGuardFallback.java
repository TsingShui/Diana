public final class PathGuardFallback {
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

    public static int evaluate(int input, int selector) {
        mark(0);
        int value = input ^ selector;
        if (selector == 4) {
            mark(1);
            mark(2);
            mark(3);
            return 2 * 11 + selector;
        }

        mark(5);
        return value * 11 - 2 * selector;
    }

    public static void main(String[] args) {
        int input = Integer.parseInt(args[0]);
        int selector = Integer.parseInt(args[1]);
        failAt = Integer.parseInt(args[2]);
        String result;
        try {
            result = Integer.toString(evaluate(input, selector));
        } catch (Throwable fault) {
            result = fault == FAILURE ? "same-fault" : "different-fault";
        }
        System.out.println(result + "," + MARKS);
    }
}
