/* Test driver for the closed DEX grammar. The selected class is the only
 * subject on this process's classpath. Each scenario starts with fresh state.
 */
import java.io.BufferedReader;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;

final class Tap {
    static final IllegalArgumentException fault = new IllegalArgumentException();
    static final Error limit = new AssertionError("recording limit");
    static final StringBuilder events = new StringBuilder();
    static int selected;

    public static int at(int tag, int value) {
        if (events.length() > 4096) throw limit;
        events.append(tag).append('=').append(value).append(',');
        if (tag == selected) throw fault;
        return value * 3 + tag;
    }
}

public final class Evolution {
    public static void main(String[] args) throws Exception {
        Class<?> subject = Class.forName("Sample");
        try (BufferedReader input = Files.newBufferedReader(Path.of(args[0]), StandardCharsets.UTF_8)) {
            String current = "";
            Method method = null;
            for (String line; (line = input.readLine()) != null;) {
                String[] fields = line.split(":");
                if (!current.equals(fields[0])) {
                    current = fields[0];
                    method = subject.getDeclaredMethod(current, int.class, int.class);
                    if (args.length > 1) {
                        Files.writeString(Path.of(args[1]), current, StandardCharsets.US_ASCII);
                    }
                }
                Tap.selected = Integer.parseInt(fields[3]);
                Tap.events.setLength(0);
                String outcome;
                try {
                    outcome = "r" + method.invoke(null, Integer.parseInt(fields[1]), Integer.parseInt(fields[2]));
                } catch (InvocationTargetException error) {
                    if (error.getCause() == Tap.fault) {
                        outcome = "fault";
                    } else if (error.getCause() == Tap.limit) {
                        outcome = "limit";
                    } else {
                        throw error;
                    }
                }
                System.out.println(line + " " + Tap.events + outcome);
            }
        }
    }
}
