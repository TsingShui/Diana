package fixture.jvm;

public final class CheckSwitchEntry {
    public static void main(String[] args) {
        check(17, SwitchEntry.route(0, 10));
        check(3, SwitchEntry.route(2, -4));
        check(17, SwitchEntry.route(1, 10));
        check(42, SwitchEntry.route(3, 10));
        check(1324, SwitchEntry.trace());
    }

    private static void check(int expected, int actual) {
        if (actual != expected) {
            throw new AssertionError("Expected " + expected + ", got " + actual);
        }
    }
}
