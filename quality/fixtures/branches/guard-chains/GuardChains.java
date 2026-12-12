public final class GuardChains {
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

    public static int continueOrBreak(int x, int y) {
        int z = x ^ y;
        for (int j = 0; j < 3; j++) {
            if (mark(4, 3) < z) {
                z ^= z;
                continue;
            }
            y = z;
            if (x >= z || mark(5, y) < z) break;
            if (x >= 0) x += y;
        }
        return y;
    }

    public static int guarded(int x, int y) {
        int z = x ^ y;
        for (int j = 0; j < 3; j++) {
            y ^= y;
            if (mark(4, 3) < z) {
                z ^= mark(3, z);
                continue;
            }
            y = z;
            if (x >= z || mark(5, y) < z) break;
            if (x >= -1) x += mark(6, y);
            else x -= mark(8, x) + mark(9, x);
        }
        return mark(1, x) + mark(2, y);
    }

    public static int intervening(int x, int y) {
        int z = y;
        if (x == y) return y;
        if (x == 3) return mark(8, x);
        if (y != x) z = -1;
        else z = mark(11, x);
        return x * 21 + z;
    }

    public static void main(String[] args) {
        int x = Integer.parseInt(args[1]);
        int y = Integer.parseInt(args[2]);
        mask = Integer.parseInt(args[3]);
        String result;
        try {
            result = Integer.toString(switch (args[0]) {
                case "continueOrBreak" -> continueOrBreak(x, y);
                case "guarded" -> guarded(x, y);
                case "intervening" -> intervening(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
