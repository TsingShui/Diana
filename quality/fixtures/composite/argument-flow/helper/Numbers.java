package fixture;

public final class Numbers {
    public static int select(int mode, long time, int left, int right) {
        if (mode <= 0) {
            return right;
        }
        return left + 1;
    }
}
