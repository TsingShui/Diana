public final class CleanupResultsNested {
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

    public static int capture(int x, int y) {
        int z = x;
        try {
            x = mark(4, y);
            try {
                y = mark(5, y);
            } finally {
                mark(10, x);
            }
        } catch (IllegalArgumentException e) {
            z -= mark(11, y);
        }
        return 0;
    }

    public static int adapter(int x, int y) {
        int z = x;
        try {
            x = mark(4, y);
            try {
                y = mark(5, y * y);
            } finally {
                mark(10, x);
            }
        } catch (IllegalArgumentException e) {
            z -= mark(11, y);
        }
        return x * 21 + y * 2 + z;
    }

    public static int split(int x, int y) {
        int z = y;
        try {
            x = mark(5, z);
            try {
                x = mark(6, 1) + x;
                x -= mark(14, y);
            } finally {
                y += y != x ? 3 : mark(10, 0);
                mark(17, z);
            }
        } catch (IllegalArgumentException e) {
        }
        return x + y + z;
    }

    public static int suffix(int x, int y) {
        int z = x ^ y;
        try {
            for (int j = 0; j < 3; j++) {
                y -= mark(13, z);
                if (x != 3) break;
            }
        } finally {
            y = y < z ? (x > 0 ? 1 : mark(7, y)) : x;
            mark(16, z);
        }
        return 0;
    }

    public static void main(String[] args) {
        int x = Integer.parseInt(args[1]);
        int y = Integer.parseInt(args[2]);
        mask = Integer.parseInt(args[3]);
        String result;
        try {
            result = Integer.toString(switch (args[0]) {
                case "capture" -> capture(x, y);
                case "adapter" -> adapter(x, y);
                case "split" -> split(x, y);
                case "suffix" -> suffix(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
