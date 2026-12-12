public final class LoopFlagsNested {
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

    public static int probe(int x, int y) {
        int z = isBelow(x) ? 0 : 1;
        if (z != 1) return mark(12, z);
        for (int j = 0; j < y; j++) {
            boolean done = false;
            for (int k = 0; k < 2; k++) {
                if (mark(4, j + k) >= x) {
                    done = true;
                    break;
                }
            }
            if (done) z = 0;
            if (z == 0) break;
        }
        return mark(8, z);
    }

    public static int reverse(int x, int y) {
        int z = isBelow(x) ? 1 : 0;
        for (int j = 0; j < y; j++) {
            if (mark(4, j) >= x) z = 0;
            if (z == 0) break;
        }
        return mark(8, z);
    }

    public static int routed(int x, int y) {
        int z = isBelow(x) ? 1 : 0;
        if (z != 1) return mark(12, z);
        for (int j = 0; j < y; j++) {
            if (mark(4, j) == x) z = 0;
            if (z == 0) break;
        }
        return mark(8, z);
    }

    public static void main(String[] args) {
        int x = Integer.parseInt(args[1]);
        int y = Integer.parseInt(args[2]);
        mask = Integer.parseInt(args[3]);
        String result;
        try {
            result = Integer.toString(switch (args[0]) {
                case "probe" -> probe(x, y);
                case "reverse" -> reverse(x, y);
                case "routed" -> routed(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
