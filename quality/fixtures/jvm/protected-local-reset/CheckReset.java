public final class CheckReset {
    public static void main(String[] args) {
        String method = args[0];
        int input = Integer.parseInt(args[1]);
        int delta = Integer.parseInt(args[2]);
        ResetEffects.stateFault = Integer.parseInt(args[3]);
        ResetEffects.argumentFault = Integer.parseInt(args[4]);

        String outcome;
        try {
            int value = switch (method) {
                case "protected" -> ProtectedReset.run(input);
                case "sibling" -> SiblingReset.run(input, delta);
                default -> throw new AssertionError(method);
            };
            outcome = "return:" + value;
        } catch (IllegalStateException | IllegalArgumentException failure) {
            outcome = "throw:" + failure.getClass().getSimpleName() + ":" + failure.getMessage();
        }
        System.out.println(outcome + "|" + ResetEffects.trace);
    }
}
