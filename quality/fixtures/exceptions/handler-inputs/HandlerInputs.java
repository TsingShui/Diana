public final class HandlerInputs {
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

    public static int keep(int x, int y) {
        try {
            mark(12, 0);
        } catch (IllegalArgumentException e) {
            y = 0;
        }
        return y;
    }

    public static int replace(int x, int y) {
        try {
            x += mark(5, -1);
            x = mark(8, x) - 3;
        } catch (IllegalArgumentException e) {
            y = 1;
        }
        return x * 21 + y * 2;
    }

    public static int predicate(int x, int y) {
        int z = y;
        try {
            if (mark(6, x) <= 1) {
                z = 1;
            }
            x -= mark(9, y);
        } catch (IllegalArgumentException e) {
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
                case "keep" -> keep(x, y);
                case "replace" -> replace(x, y);
                case "predicate" -> predicate(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
