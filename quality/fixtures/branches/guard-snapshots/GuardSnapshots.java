public final class GuardSnapshots {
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

    public static int route(int x, int y) {
        int z = x - mark(9, 3);
        return y < z ? mark(2, z) : mark(4, mark(3, 1));
    }

    public static int join(int x, int y) {
        int z = x;
        y -= z;
        x += mark(8, mark(7, z));
        z -= mark(9, 3);
        return y < z ? mark(2, z) : mark(4, mark(3, 1));
    }

    public static int prefix(int x, int y) {
        int z = mark(1, y);
        for (int j = 0; j < 3; j++) {
            z += mark(8, x) ^ -1;
            if (x > y) {
                y--;
                continue;
            }
            y ^= mark(9, y);
            if (y < 1) break;
            if (mark(11, 3) != x || y >= 1) {
                z += 1 ^ mark(12, 3);
            }
        }
        return (z ^ x) - y;
    }

    public static void main(String[] args) {
        int x = Integer.parseInt(args[1]);
        int y = Integer.parseInt(args[2]);
        mask = Integer.parseInt(args[3]);
        String result;
        try {
            result = Integer.toString(switch (args[0]) {
                case "route" -> route(x, y);
                case "join" -> join(x, y);
                case "prefix" -> prefix(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
