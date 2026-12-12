public final class HandlerLifetimes {
    private static final StringBuilder events = new StringBuilder();
    private static final IllegalArgumentException fault = new IllegalArgumentException();
    private static int mask;

    static int mark(int site, int value) {
        events.append(site).append(':').append(value).append('/');
        if ((mask & (1 << site)) != 0) {
            throw fault;
        }
        return value * 3 + site;
    }

    public static int commit(int x, int y) {
        int z = y;
        try {
            y ^= mark(2, y) ^ 0;
            x -= z;
        } catch (IllegalArgumentException caught) {
            z ^= mark(9, 1);
        }
        return x + y + z;
    }

    public static int snapshot(int x, int y) {
        int z = y;
        try {
            if (mark(3, 3) <= x || x <= y) {
                y += 1 * mark(4, z);
            } else {
                z += z;
            }
            x = mark(6, z - 1);
        } catch (IllegalArgumentException caught) {
            x = mark(7, x);
        }
        return (z ^ x) - y;
    }

    public static int relay(int x, int y) {
        int z = 0;
        try {
            if (z != y) {
                y = mark(1, 3) * y + 0;
            }
            z ^= y;
        } catch (IllegalArgumentException caught) {
            // Keep the initial z and y.
        }
        return mark(2, z) + y;
    }

    public static int once(int x, int y) {
        int z = x ^ y;
        try {
            if (x != z || z != 3) {
                x += mark(4, z);
            }
            z = -1 * mark(7, x);
        } catch (IllegalArgumentException caught) {
            x = y;
        }
        return (z ^ x) - y;
    }

    public static int protectedRead(int x, int y) {
        int z = y;
        try {
            if (-1 >= x) {
                z -= mark(4, mark(3, x));
            } else {
                y += mark(5, z);
            }
            x += x < y ? z ^ -1 : mark(9, mark(8, y));
        } catch (IllegalArgumentException caught) {
            y -= mark(10, x);
        }
        return z;
    }

    public static int landing(int x, int y) {
        int z = y;
        try {
            if (x >= -1) {
                z = y ^ (z >= 1 ? mark(4, y) : y);
            } else {
                x = mark(5, x);
            }
            return mark(1, x);
        } finally {
            y += mark(7, mark(6, y));
            mark(8, z);
        }
    }

    public static void main(String[] args) {
        int x = Integer.parseInt(args[1]);
        int y = Integer.parseInt(args[2]);
        mask = Integer.parseInt(args[3]);
        String result;
        try {
            result = Integer.toString(switch (args[0]) {
                case "commit" -> commit(x, y);
                case "snapshot" -> snapshot(x, y);
                case "relay" -> relay(x, y);
                case "once" -> once(x, y);
                case "protectedRead" -> protectedRead(x, y);
                case "landing" -> landing(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
