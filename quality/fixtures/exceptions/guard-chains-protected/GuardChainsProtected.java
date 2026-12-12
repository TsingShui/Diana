public final class GuardChainsProtected {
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

    public static int compose(int x, int y) {
        int z = y;
        try {
            if (y > x) {
                z += z * 0;
            } else {
                y = mark(7, (mark(1, 3) != mark(2, 0) && y > x) ?
                        (y > 0 ? mark(5, y) : x) : z);
            }
            x -= mark(3, 0);
        } catch (IllegalArgumentException e) {
            z ^= mark(4, y);
        }
        return x + y + z;
    }

    public static int reversed(int x, int y) {
        int z = y;
        try {
            y = 3 > y ? x * mark(6, z) : 3 * mark(3, z);
            if (y != 1 || y == z) return 1;
            if (z != x) z = z != y ? -1 : mark(11, x) + 1;
            else x = mark(15, x);
            return x * 21 + y * 2 + z;
        } finally {
            z ^= y;
            mark(16, y);
        }
    }

    public static int alternative(int x, int y) {
        int z = mark(1, 1);
        try {
            z = z * -1 - (y + 1);
            if (z >= x || mark(7, y) != -1) return y;
            if (x <= z && x <= y) x -= mark(9, 3) ^ z;
            else y -= x;
            return -1 - (mark(2, y) - y);
        } finally {
            y += mark(6, -1);
            mark(11, x);
        }
    }

    public static void main(String[] args) {
        int x = Integer.parseInt(args[1]);
        int y = Integer.parseInt(args[2]);
        mask = Integer.parseInt(args[3]);
        String result;
        try {
            result = Integer.toString(switch (args[0]) {
                case "compose" -> compose(x, y);
                case "reversed" -> reversed(x, y);
                case "alternative" -> alternative(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
