public final class CleanupCopiesNested {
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

    public static int pending(int x, int y) {
        int z = y;
        try {
            y ^= mark(3, 0);
            try {
                y -= z;
                if (y >= z || mark(8, 3) > x) {
                    z -= mark(9, -1) + 1;
                } else {
                    x += mark(11, z);
                }
            } finally {
                z -= mark(4, y);
                mark(12, y);
            }
        } catch (IllegalArgumentException e) {
            z -= mark(13, -1);
        }
        return y;
    }

    public static int paired(int x, int y) {
        int z = x;
        for (int j = 0; j < 3; j++) {
            try {
                y ^= mark(7, x);
                if (x >= z) x = mark(14, x);
                else y = 1;
            } catch (IllegalArgumentException e) {
                z = 1;
            }
            z = mark(9, z);
        }
        return y;
    }

    public static int offset(int x, int y) {
        int z = x;
        for (int j = 0; j < 3; j++) {
            try {
                y ^= mark(7, x);
                if (x >= z) x = mark(15, mark(14, x));
                else y = 1;
            } catch (IllegalArgumentException e) {
                z = 1;
            }
            z = x != z ? mark(9, z) : mark(10, 0);
        }
        return x * 21 + y * 2 + z;
    }

    public static int dispatch(int x, int y) {
        int z = x;
        try {
            x += x * 0;
            try {
                z = y;
                if (x <= y) x -= mark(11, y);
            } finally {
                y -= mark(7, mark(6, mark(5, 3)));
                mark(14, z);
            }
        } catch (IllegalArgumentException e) {
            y += 3;
        }
        return x * 21 + y * 2 + z;
    }

    public static int sharedEntry(int x, int y) {
        int z = x ^ y;
        try {
            try {
                x = (-1 <= z ? (y > z && z < -1 ? mark(2, y) : mark(3, z)) :
                        mark(5, 0)) != -1 ? -1 : 1 ^ (1 + mark(1, z));
            } finally {
                x -= mark(8, 3);
                mark(15, y);
            }
        } catch (IllegalArgumentException e) {
            x ^= 0;
        }
        return mark(4, mark(1, x));
    }

    public static void main(String[] args) {
        int x = Integer.parseInt(args[1]);
        int y = Integer.parseInt(args[2]);
        mask = Integer.parseInt(args[3]);
        String result;
        try {
            result = Integer.toString(switch (args[0]) {
                case "pending" -> pending(x, y);
                case "paired" -> paired(x, y);
                case "offset" -> offset(x, y);
                case "dispatch" -> dispatch(x, y);
                case "sharedEntry" -> sharedEntry(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
