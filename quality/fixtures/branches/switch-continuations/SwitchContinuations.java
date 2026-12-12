public final class SwitchContinuations {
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

    public static int oldWord(int x, int y) {
        int z = x + 2;
        switch (y & 3) {
            case 0: x += mark(5, y) + mark(6, -1);
            case 1:
                y = mark(7, x);
                if (mark(11, y) == x) break;
            case 2: y ^= mark(8, x);
            default: x -= mark(13, y);
        }
        return x + y + z;
    }

    public static int rotate(int x, int y) {
        int z = x;
        switch (x & 3) {
            case 0: x = mark(3, 0);
            case 1:
                z = 0;
                if (y < x && y == 3) break;
            case 2: y += mark(4, z);
            default:
                if (z <= 0 && x >= 1) z ^= mark(8, z);
        }
        return mark(1, x);
    }

    public static int beforeUpdate(int x, int y) {
        int z = x ^ y;
        switch (y & 3) {
            case 0: x = mark(4, 1);
            case 1:
                x--;
                if (z <= x && x != 1) break;
            case 2: y -= mark(5, 3) ^ -1;
            default: z += mark(8, 1);
        }
        return mark(1, y);
    }

    public static int nestedJoin(int x, int y) {
        int z = mark(1, y);
        for (int j = 0; j < 3; j++) {
            switch (x & 3) {
                case 0:
                    x += mark(2, y);
                    break;
                case 1:
                    x++;
                    continue;
                default:
                    y ^= x;
            }
            try {
                y ^= mark(7, 3);
                if (z < y) {
                    z = mark(12, -1 + mark(11, -1));
                } else {
                    z = x;
                }
            } catch (IllegalArgumentException e) {
                z = x;
            }
            z += y;
        }
        return mark(5, z) + mark(6, y);
    }

    public static void main(String[] args) {
        int x = Integer.parseInt(args[1]);
        int y = Integer.parseInt(args[2]);
        mask = Integer.parseInt(args[3]);
        String result;
        try {
            result = Integer.toString(switch (args[0]) {
                case "oldWord" -> oldWord(x, y);
                case "rotate" -> rotate(x, y);
                case "beforeUpdate" -> beforeUpdate(x, y);
                case "nestedJoin" -> nestedJoin(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
