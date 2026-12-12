public final class ComparisonEdgesProtected {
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

    public static int unequal(int x, int y) {
        int z = x ^ y;
        try {
            y -= mark(6, 0);
            if (y != z && y == z) return mark(16, y) - 0;
            if (y <= x) {
                z = mark(14, z);
            } else {
                y ^= x != 0 ? y : 1;
            }
            return x * 21 + y * 2 + z;
        } finally {
            x ^= -1 - mark(9, z);
            mark(15, x);
        }
    }

    public static int swapped(int x, int y) {
        int z = x;
        try {
            z -= mark(4, y);
            if (z > y || x >= z) return mark(12, x) * 0;
            if (z > y && y >= z) {
                z ^= y <= y ? 0 : mark(9, 0);
            } else {
                x ^= x < -1 ? x : y;
            }
            return x * 21 + y * 2 + z;
        } finally {
            y -= mark(5, 0);
            mark(11, y);
        }
    }

    public static int handler(int x, int y) {
        int z = x + 2;
        try {
            if (z != 0) {
                x += mark(3, 0);
            } else {
                z = mark(8, x);
            }
            z ^= mark(9, z);
        } catch (IllegalArgumentException e) {
            y += mark(10, z) - mark(11, y);
        }
        return x * 21 + y * 2 + z;
    }

    public static int repeated(int x, int y) {
        int z = x ^ y;
        try {
            if (z != -1) {
                z = z >= y ? y : mark(8, y);
            } else {
                y += y;
            }
            z ^= mark(12, x);
        } catch (IllegalArgumentException e) {
            x += mark(13, 3);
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
                case "unequal" -> unequal(x, y);
                case "swapped" -> swapped(x, y);
                case "handler" -> handler(x, y);
                case "repeated" -> repeated(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
