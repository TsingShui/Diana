public final class HandlerInputsNested {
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

    public static int observe(int x, int y) {
        int z = x;
        try {
            try {
                z += mark(10, z);
                x -= mark(11, z) < 3 ? mark(12, -1) : 3;
            } catch (IllegalArgumentException e) {
                y = -1;
            }
        } finally {
            mark(13, y);
        }
        return x * 21 + y * 2 + z;
    }

    public static int pending(int x, int y) {
        int z = x + 2;
        try {
            x ^= y;
            if (y == x) return z;
            if (mark(8, x) <= z) {
                x = y;
            } else {
                x = 0;
            }
            return mark(1, 0);
        } finally {
            mark(6, x);
            mark(10, y);
        }
    }

    public static int arm(int x, int y) {
        int z = y;
        try {
            if (x < 1) {
                z = mark(7, y);
            } else {
                z = 1;
            }
            x -= mark(9, y);
        } catch (IllegalArgumentException e) {
            mark(11, z);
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
                case "observe" -> observe(x, y);
                case "pending" -> pending(x, y);
                case "arm" -> arm(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
