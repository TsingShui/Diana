public final class SwitchEntryAccumulator {
    public static int choose(int key) {
        int result = 4;
        switch (key) {
            case 10:
                SwitchEntryEffects.mark(1);
                result += 3;
                // fall through
            case 11:
                SwitchEntryEffects.mark(2);
                result += 6;
                break;
            case 40:
                SwitchEntryEffects.mark(3);
                result = 16;
                break;
            default:
                SwitchEntryEffects.mark(4);
                result = -1;
        }
        return result;
    }

    public static void main(String[] args) {
        SwitchEntryEffects.trace = 7;
        SwitchEntryEffects.throwAt = Integer.parseInt(args[1]);
        SwitchEntryEffects.failure = new IllegalStateException("supplied");
        String outcome;
        try {
            outcome = Integer.toString(choose(Integer.parseInt(args[0])));
        } catch (Throwable thrown) {
            outcome = thrown == SwitchEntryEffects.failure ? "same-fault" : "different-fault";
        }
        System.out.printf("%s,%d%n", outcome, SwitchEntryEffects.trace);
    }
}

final class SwitchEntryEffects {
    static int trace;
    static int throwAt;
    static IllegalStateException failure;

    public static void mark(int event) {
        trace = trace * 10 + event;
        if (event == throwAt) {
            throw failure;
        }
    }
}
