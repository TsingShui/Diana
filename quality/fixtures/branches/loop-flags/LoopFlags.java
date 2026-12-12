public final class LoopFlags {
    private static final StringBuilder events = new StringBuilder();
    private static final IllegalArgumentException fault = new IllegalArgumentException();
    private static int mask;

    static int mark(int site, int value) {
        if (events.length() > 512) throw new AssertionError("recording limit");
        events.append(site).append(':').append(value).append('/');
        if ((mask & (1 << site)) != 0) {
            throw fault;
        }
        return value * 3 + site;
    }

    static boolean isBelow(int value) {
        return value < 0;
    }

    public static int word(int x, int y) {
        int z = isBelow(x) ? 0 : 1;
        for (int j = 0; j < y; j++) {
            if (mark(4, j) == x) z = 0;
            if (z == 0) break;
        }
        return z;
    }

    public static int use(int x, int y) {
        int z = isBelow(x) ? 0 : 1;
        for (int j = 0; j < y; j++) {
            if (mark(4, j) == x) z = 0;
            if (z == 0) break;
        }
        return mark(8, z);
    }

    public static int test(int x, int y) {
        int z = isBelow(x) ? 1 : 0;
        if (z != 1) return z;
        for (int j = 0; j < y; j++) {
            if (mark(4, j) == x) z = 0;
            if (z == 0) break;
        }
        return z;
    }

    public static void main(String[] args) {
        int x = Integer.parseInt(args[1]);
        int y = Integer.parseInt(args[2]);
        mask = Integer.parseInt(args[3]);
        String result;
        try {
            result = Integer.toString(switch (args[0]) {
                case "word" -> word(x, y);
                case "use" -> use(x, y);
                case "test" -> test(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
