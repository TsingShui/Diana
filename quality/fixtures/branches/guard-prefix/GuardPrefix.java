public final class GuardPrefix {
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

    public static int evaluate(int key, int value) {
        if (mark(1, key) <= value) {
            value += 3;
        }
        return mark(2, key) + mark(3, value);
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
