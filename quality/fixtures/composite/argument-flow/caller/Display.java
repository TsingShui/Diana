package fixture;

public final class Display {
    static native void publish(int value, long time);

    public static void render(int mode, long time, int left, int right) {
        int selected = Numbers.select(mode, time, left, right);
        publish(selected, time);
    }
}
