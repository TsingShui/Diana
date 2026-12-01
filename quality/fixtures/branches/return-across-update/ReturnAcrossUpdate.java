public final class ReturnAcrossUpdate {
    private static int trace;
    private static int faultAt;
    private static IllegalStateException failure;

    private static void mark(int digit) {
        trace = trace * 10 + digit;
        if (digit == faultAt) {
            throw failure;
        }
    }

    public static int route(int left, int right) {
        mark(0);
        right ^= left;
        boolean enterSix = left >= -4;
        boolean finish = false;
        if (!enterSix) {
            mark(1);
            right -= left;
            if (left == -1) {
                finish = true;
            } else {
                mark(2);
                left ^= right;
                enterSix = left >= -4;
            }
        }
        if (!finish && enterSix) {
            mark(6);
            left ^= right;
            finish = left < 4;
        }
        if (!finish) {
            mark(7);
            right = left;
            if (left >= 0) {
                return left * 11 + right;
            }
            mark(8);
            left += 2;
            if (left != 0) {
                return left * 11 + right;
            }
        }
        mark(9);
        return (-3 - left) * 11 + right;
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
