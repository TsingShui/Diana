public final class LoopSnapshotsNested {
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

    public static int late(int x, int y) {
        int z = x;
        for (int j = 0; j < 3; j++) {
            try {
                y = x;
                if (-1 <= z) {
                    x -= 0;
                } else {
                    y = mark(11, z) - (y <= 3 ? mark(12, z) : 0);
                }
            } catch (IllegalArgumentException e) {
                y -= mark(5, -1);
            }
            y -= mark(6, z);
        }
        return x * 21 + y * 2 + z;
    }

    public static int carried(int x, int y) {
        int z = x;
        for (int j = 0; j < 3; j++) {
            try {
                y = x;
                if (z >= 0) {
                    x += j;
                } else {
                    y = mark(4, z);
                }
            } catch (IllegalArgumentException e) {
                y ^= mark(5, x);
            }
            y -= mark(6, x);
            if (j == 1 && z == -1) break;
        }
        return x * 21 + y * 2 + z;
    }

    public static void main(String[] args) {
        int x = Integer.parseInt(args[1]);
        int y = Integer.parseInt(args[2]);
        mask = Integer.parseInt(args[3]);
        String result;
        try {
            result = Integer.toString(switch (args[0]) {
                case "late" -> late(x, y);
                case "carried" -> carried(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
