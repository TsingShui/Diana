public final class SiblingReset {
    public static int run(int input, int delta) {
        int value = 0;
        try {
            value = ResetEffects.mark(1, input);
            ResetEffects.mark(2, value);
            if (input < 0) {
                throw new IllegalArgumentException("negative");
            }
        } catch (IllegalStateException caught) {
            ResetEffects.mark(3, value);
            value = 0;
        } catch (IllegalArgumentException caught) {
            value = ResetEffects.mark(4, value + delta);
        }
        return ResetEffects.mark(5, value);
    }
}
