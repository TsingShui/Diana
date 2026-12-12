public final class LoopContinuations {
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

    public static int rejoin(int x, int y) {
        int z = mark(1, y);
        for (int j = 0; j < 3; j++) {
            try {
                y ^= mark(7, 3);
                if (z < y) {
                    z = mark(12, -1 + mark(11, -1));
                } else {
                    z = x;
                }
            } catch (IllegalArgumentException e) {
                z = x;
            }
            z += y;
        }
        return mark(5, z) + mark(6, y);
    }

    public static int previous(int x, int y) {
        int z = mark(1, 1);
        for (int j = 0; j < 3; j++) {
            y = z;
            if (x > 0) {
                x -= mark(8, 0);
                continue;
            }
            z += x;
            if (z > x) break;
        }
        return (z + y) - mark(3, z);
    }

    public static int integer(int x, int y) {
        int z = 1;
        for (int j = 0; j < 3; j++) {
            try {
                x ^= x;
                if (x == y) z -= mark(11, y);
            } catch (IllegalArgumentException e) {
                z -= z - z;
            }
            y ^= mark(6, z);
        }
        return (x == z ? 0 : mark(2, y)) * mark(3, y);
    }

    public static void main(String[] args) {
        int x = Integer.parseInt(args[1]);
        int y = Integer.parseInt(args[2]);
        mask = Integer.parseInt(args[3]);
        String result;
        try {
            result = Integer.toString(switch (args[0]) {
                case "rejoin" -> rejoin(x, y);
                case "previous" -> previous(x, y);
                case "integer" -> integer(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
