public final class WordLifetimes {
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
        int initial = x + 2;
        switch (x & 3) {
            case 0:
                x += mark(8, y);
                break;
            case 1:
                y += x;
                break;
            default:
                x -= y;
        }
        return x + y + initial;
    }

    public static int carried(int x, int y) {
        for (int j = 0; j < 3; j++) {
            y -= x;
            x += mark(6, mark(5, x));
        }
        return (0 ^ x) - y;
    }

    public static int swap(int x, int y) {
        int z = y;
        switch (x & 3) {
            case 0:
                y += mark(5, 1);
                break;
            case 1:
                z += mark(8, mark(7, x));
                break;
            default:
                z ^= -1;
        }
        return mark(3, y) + mark(4, z);
    }

    public static int words(int x, int y) {
        int z = x ^ y;
        if (x >= 3) {
            z = 1;
        } else {
            x = 0;
        }
        z ^= z;
        return (z ^ x) - y;
    }

    public static int implied(int x, int y) {
        int z = y;
        switch (y & 3) {
            case 0:
                y ^= mark(7, y);
                break;
            case 1:
                if (x == z && mark(8, 3) <= 0) {
                    x ^= x != z ? mark(9, 3) : x;
                } else {
                    x ^= mark(10, z);
                }
                break;
            default:
                x = mark(13, x);
        }
        return z > y ? mark(2, 1) + mark(3, x) : mark(4, x);
    }

    public static int oneTest(int x, int y) {
        int z = x + 2;
        x += -mark(7, -1) + mark(8, x);
        z -= x == z ? mark(9, 3) : mark(10, 0);
        y -= mark(11, y);
        return mark(4, 1);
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
                case "oneTest" -> oneTest(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
