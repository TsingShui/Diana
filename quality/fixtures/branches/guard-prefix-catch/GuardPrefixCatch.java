public final class GuardPrefixCatch {
    private static final StringBuilder events = new StringBuilder();
    private static final IllegalArgumentException fault = new IllegalArgumentException();
    private static int mask;

    static int mark(int site, int value) {
        events.append(site).append(':').append(value).append('/');
        if ((mask & (1 << site)) != 0) {
            throw fault;
        }
        return value * 3 + site;
    }

    static int pair(int left, int right) {
        events.append("5:").append(left).append(':').append(right).append('/');
        if ((mask & 32) != 0) {
            throw fault;
        }
        return left * 11 - right;
    }

    public static int evaluate(int key, int value) {
        if (key < 0) {
            return value;
        }
        try {
            if (mark(1, key) <= value) {
                value += 3;
            }
            return pair(mark(2, key), mark(3, value));
        } catch (IllegalArgumentException caught) {
            return mark(4, key);
        }
    }

    public static void main(String[] args) {
        mask = Integer.parseInt(args[2]);
        String result;
        try {
            result = Integer.toString(evaluate(Integer.parseInt(args[0]), Integer.parseInt(args[1])));
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
