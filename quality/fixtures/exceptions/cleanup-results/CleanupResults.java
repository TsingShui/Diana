public final class CleanupResults {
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

    public static int afterLoop(int x, int y) {
        int z = x;
        try {
            for (int j = 0; j < 3; j++) {
                if (x == 0) break;
                y += mark(5, z);
            }
        } finally {
            x -= mark(6, z);
            mark(11, x);
        }
        return x;
    }

    public static int escapingWrite(int x, int y) {
        int z = y;
        try {
            try {
                y += mark(9, 3);
            } finally {
                y += 0;
                mark(10, x);
            }
        } catch (IllegalArgumentException e) {
        }
        return mark(3, y);
    }

    public static int rethrow(int x, int y) {
        int z = y;
        try {
            try {
                y ^= mark(7, z);
            } finally {
                z ^= 3;
                mark(14, z);
            }
        } catch (IllegalArgumentException e) {
            y -= x > z ? mark(16, z) : mark(17, z);
        }
        return 0;
    }

    public static int reset(int x, int y) {
        int z = x + 2;
        try {
            z ^= mark(3, z);
            try {
                x ^= mark(8, x);
            } finally {
                mark(12, z);
            }
        } catch (IllegalArgumentException e) {
            x = 0;
        }
        return x;
    }

    public static void main(String[] args) {
        int x = Integer.parseInt(args[1]);
        int y = Integer.parseInt(args[2]);
        mask = Integer.parseInt(args[3]);
        String result;
        try {
            result = Integer.toString(switch (args[0]) {
                case "afterLoop" -> afterLoop(x, y);
                case "escapingWrite" -> escapingWrite(x, y);
                case "rethrow" -> rethrow(x, y);
                case "reset" -> reset(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
