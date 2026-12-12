public final class ComparisonEdges {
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

    public static int exclusive(int x, int y) {
        int z = x ^ y;
        try {
            x ^= y;
            if (z <= 1 || x > 1) return mark(12, x);
            if (mark(7, 0) >= -1) {
                y ^= x - z;
            } else {
                x -= y;
            }
            return mark(1, x) + mark(2, y);
        } finally {
            y -= mark(5, 0);
            mark(11, y);
        }
    }

    public static int changed(int x, int y) {
        if (x > y) {
            x = mark(1, x);
            if (x <= y) return mark(2, x);
        }
        return mark(3, y);
    }

    public static int multiple(int x, int y) {
        if (x < y || mark(1, x) > y) {
            if (x >= y) return mark(2, x);
            return mark(3, y);
        }
        return mark(4, y);
    }

    public static void main(String[] args) {
        int x = Integer.parseInt(args[1]);
        int y = Integer.parseInt(args[2]);
        mask = Integer.parseInt(args[3]);
        String result;
        try {
            result = Integer.toString(switch (args[0]) {
                case "exclusive" -> exclusive(x, y);
                case "changed" -> changed(x, y);
                case "multiple" -> multiple(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
