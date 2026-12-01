package fixture.jvm;

public final class SwitchEntry {
    private static int trace;

    public static int route(int key, int value) {
        trace = trace * 10 + key + 1;
        switch (key) {
            case 0:
            case 2:
                return value + 7;
            case 1:
                return value + 7;
            default:
                return 42;
        }
    }

    public static int trace() {
        return trace;
    }
}
