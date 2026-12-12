public final class LoopSnapshots {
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

    public static int restore(int x, int y) {
        int z = x;
        for (int j = 0; j < 3; j++) {
            try {
                y = x;
                if (0 <= z) {
                    x -= 0;
                } else {
                    y = mark(11, z);
                }
            } catch (IllegalArgumentException e) {
                y -= -1;
            }
            y -= z;
        }
        return y;
    }

    public static int rotate(int x, int y) {
        int z = x;
        for (int j = 0; j < 3; j++) {
            try {
                y = x;
                if (-1 <= z) {
                    x -= 0;
                } else {
                    y = mark(11, z);
                }
            } catch (IllegalArgumentException e) {
                y -= mark(5, x);
            }
            y -= mark(6, z);
        }
        return y;
    }

    public static void main(String[] args) {
        int x = Integer.parseInt(args[1]);
        int y = Integer.parseInt(args[2]);
        mask = Integer.parseInt(args[3]);
        String result;
        try {
            result = Integer.toString(switch (args[0]) {
                case "restore" -> restore(x, y);
                case "rotate" -> rotate(x, y);
                default -> throw new IllegalArgumentException();
            });
        } catch (RuntimeException escaped) {
            result = escaped == fault ? "same-fault" : "unexpected";
        }
        System.out.println(result + "," + events);
    }
}
