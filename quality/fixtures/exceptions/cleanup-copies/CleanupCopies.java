public final class CleanupCopies {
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

    public static int compare(int x, int y) {
        int z = x;
        try {
            z = y;
            try {
                mark(4, x);
            } finally {
                mark(9, x);
            }
        } catch (IllegalArgumentException e) {
            z = x;
        }
        return z >= x ? 0 : 1;
    }

    public static int reset(int x, int y) {
        int z = y;
        try {
            z = mark(3, x);
            try {
                mark(4, x);
            } finally {
                mark(9, x);
            }
        } catch (IllegalArgumentException e) {
            z = 0;
        }
        return z + x;
    }

    public static int commit(int x, int y) {
        int z = x;
        try {
            z = mark(3, z);
            try {
                mark(4, x);
            } finally {
                mark(5, 0);
                mark(9, x);
            }
        } catch (IllegalArgumentException e) {
            z = x;
        }
        return (z >= x ? -1 : 1) * x;
    }

    public static int emptyEntry(int x, int y) {
        int z = x ^ y;
        try {
            try {
                x = (-1 <= z ? (z < -1 ? mark(2, y) : z) : 0) != 0 ?
                        -1 : mark(1, z);
            } finally {
                x -= mark(8, 3);
                mark(15, y);
            }
        } catch (IllegalArgumentException e) {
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
                case "compare" -> compare(x, y);
                case "reset" -> reset(x, y);
                case "commit" -> commit(x, y);
                case "emptyEntry" -> emptyEntry(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
