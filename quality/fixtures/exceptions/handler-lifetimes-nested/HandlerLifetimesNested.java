public final class HandlerLifetimesNested {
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
        int z = x + 2;
        try {
            if (mark(5, 0) >= z || 0 <= 3) {
                x = z;
            } else {
                x += 3;
            }
            z ^= -1;
        } catch (IllegalArgumentException caught) {
            y += mark(8, x) ^ 1;
        }
        return x * 21 + y * 2 + z;
    }

    public static int relay(int x, int y) {
        int z = 0;
        try {
            if (y <= x) {
                y -= mark(2, 0);
            }
            z ^= y;
        } catch (IllegalArgumentException caught) {
            z ^= ((mark(1, y) ^ 1) * mark(8, x)) ^ (y ^ mark(11, 1));
        }
        return mark(2, z) + mark(3, y);
    }

    public static int once(int x, int y) {
        int z = x ^ y;
        try {
            if (z < y) {
                x = mark(8, mark(7, x));
            } else {
                y = z + mark(10, -1);
            }
            y += mark(11, x) ^ (x != z ? mark(13, 3) : 1);
        } catch (IllegalArgumentException caught) {
            z = mark(14, 1);
        }
        return (z ^ x) - y;
    }

    public static int protectedRead(int x, int y) {
        int z = x ^ y;
        try {
            if (y >= x) {
                y ^= mark(4, y);
            } else {
                x += mark(5, 3) + x;
            }
            return mark(1, z) + mark(2, y);
        } finally {
            mark(6, x);
        }
    }

    public static int landing(int x, int y) {
        int z = y;
        try {
            if (x >= -1) {
                z = y ^ (z >= 1 ? mark(4, y) : y);
            } else {
                x = mark(5, x);
            }
            return mark(1, x) + mark(2, z);
        } finally {
            y += mark(7, mark(6, y));
            mark(8, z);
        }
    }

    public static int throwingJoin(int x, int y) {
        int z = y;
        try {
            if (y > 0) {
                z = mark(7, 1);
            } else {
                x += mark(8, y);
            }
            x = (z == y ? mark(10, y) : mark(11, z)) * (mark(12, 3) - x);
        } catch (IllegalArgumentException caught) {
            // The current values reach the common return.
        }
        return x + y + z;
    }

    public static int snapshot(int x, int y) {
        int z = y;
        try {
            if (mark(3, 3) <= x || x <= y) {
                y += mark(4, z);
            } else {
                z += z;
            }
            x = mark(6, mark(9, z - 1));
        } catch (IllegalArgumentException caught) {
            x = mark(7, x);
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
                case "commit" -> commit(x, y);
                case "relay" -> relay(x, y);
                case "once" -> once(x, y);
                case "protectedRead" -> protectedRead(x, y);
                case "landing" -> landing(x, y);
                case "throwingJoin" -> throwingJoin(x, y);
                case "snapshot" -> snapshot(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
