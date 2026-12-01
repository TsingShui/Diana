public final class ProtectedReset {
    public static int run(int flag) {
        int value = 0;
        try {
            value = ResetEffects.mark(1, 1);
            ResetEffects.test(2, flag > 0);
            ResetEffects.mark(3, value);
        } catch (IllegalStateException caught) {
            ResetEffects.mark(4, value);
            value = 0;
        }
        ResetEffects.mark(5, value);
        return value;
    }
}
