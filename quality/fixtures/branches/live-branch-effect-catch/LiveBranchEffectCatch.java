public final class LiveBranchEffectCatch {
    private static final IllegalStateException failure = new IllegalStateException("selected mark");
    private static final StringBuilder events = new StringBuilder();
    private static int throwAt;

    static void mark(int event) {
        if (events.length() != 0) {
            events.append('/');
        }
        events.append(event);
        if (event == throwAt) {
            throw failure;
        }
    }

    public static int route(int key, int value) {
        mark(0);
        value = -value;
        boolean reachesSharedEffect;
        if (key == 1) {
            reachesSharedEffect = true;
        } else {
            mark(1);
            value *= -1;
            mark(2);
            if (key == 0) {
                reachesSharedEffect = false;
            } else {
                mark(3);
                key -= 3;
                reachesSharedEffect = value >= -1;
            }
        }
        if (reachesSharedEffect) {
            try {
                mark(4);
            } catch (IllegalStateException thrown) {
                mark(6);
                throw thrown;
            }
        }
        mark(5);
        return key * 11 + value;
    }

    public static void main(String[] args) {
        int key = Integer.parseInt(args[0]);
        int value = Integer.parseInt(args[1]);
        throwAt = Integer.parseInt(args[2]);
        String outcome;
        try {
            outcome = Integer.toString(route(key, value));
        } catch (RuntimeException thrown) {
            outcome = thrown == failure ? "same-fault" : "different-fault";
        }
        System.out.printf("%s,%s%n", outcome, events);
    }
}
