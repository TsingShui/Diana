public final class WordLifetimesControl {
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

    public static int entries(int x, int y) {
        int initial = x ^ y;
        try {
            if (mark(3, 1) > x) {
                x += mark(4, 1);
            } else {
                y ^= y ^ mark(5, x);
            }
            return x + y + initial;
        } finally {
            mark(9, y);
        }
    }

    public static int carried(int x, int y) {
        int initial = x + 2;
        for (int j = 0; j < 3; j++) {
            if (x > y) {
                x -= mark(6, 1);
            } else {
                x = mark(8, mark(7, x));
            }
            x = mark(9, y);
        }
        return mark(3, initial) + mark(4, y);
    }

    public static int swap(int x, int y) {
        int z = y;
        try {
            if (y >= 0) {
                y++;
            } else {
                z -= x * mark(10, 0);
            }
            z += mark(14, -1);
        } catch (IllegalArgumentException caught) {
            y = mark(15, y);
        }
        return mark(7, y) + mark(8, z);
    }

    public static int words(int x, int y) {
        int z = x;
        for (int j = 0; j < 3; j++) {
            if (z >= x) {
                y = mark(3, -1);
            } else {
                x = 3;
            }
            x ^= 0;
        }
        return (z > 1 ? z : 1) ^ 0;
    }

    public static int implied(int x, int y) {
        int z = 3;
        for (int j = 0; j < 3; j++) {
            if (z <= x) {
                z = mark(4, z);
            } else {
                x += x != 3 ? (x < z ? 1 : mark(6, y)) : x;
            }
            z = -1;
        }
        return mark(2, z) + mark(3, x);
    }

    public static int shortCircuit(int x, int y) {
        int z = x ^ y;
        if (x <= 0 && y >= -1) {
            z -= mark(7, x) + (y + (mark(3, 3) ^ 3) != 15 ? x : z);
        }
        if (0 > (mark(1, y) < z ? mark(2, x) : -1)) {
            z += 0;
        } else {
            x ^= mark(12, mark(11, y));
        }
        return 0;
    }

    public static int caughtTest(int x, int y) {
        int z = x + 2;
        try {
            x += -mark(7, -1) + mark(8, x);
            z -= x == z ? mark(9, 3) : mark(10, 0);
            y -= mark(11, y);
        } catch (IllegalArgumentException caught) {
            return mark(12, y);
        }
        return mark(4, 1);
    }

    public static int oneTest(int x, int y) {
        int z = x + 2;
        x += -mark(7, -1) + mark(8, x);
        z -= x == z ? mark(9, 3) : mark(10, 0);
        y -= mark(11, y);
        return mark(4, mark(12, y));
    }

    public static void main(String[] args) {
        int x = Integer.parseInt(args[1]);
        int y = Integer.parseInt(args[2]);
        mask = Integer.parseInt(args[3]);
        String result;
        try {
            result = Integer.toString(switch (args[0]) {
                case "entries" -> entries(x, y);
                case "carried" -> carried(x, y);
                case "swap" -> swap(x, y);
                case "words" -> words(x, y);
                case "implied" -> implied(x, y);
                case "shortCircuit" -> shortCircuit(x, y);
                case "caughtTest" -> caughtTest(x, y);
                case "oneTest" -> oneTest(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
