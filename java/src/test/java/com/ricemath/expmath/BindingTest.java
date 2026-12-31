package com.ricemath.expmath;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.RecordComponent;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.regex.Pattern;

/** Plain Java programs proving header coverage, fixture replay, errors and concurrency. */
public final class BindingTest {
    private BindingTest() {}
    private static final String[] NAMES = {
        "cf_terms", "convergents", "cf_value", "lll_reduce", "hermite_normal_form",
        "smith_normal_form", "integer_kernel", "solve_integer", "pade", "pade_eval",
        "series_reciprocal", "series_exp", "series_log", "pslq", "find_poly",
        "identify_linear", "sqrt_cf", "pell", "quadratic_cf", "pell_negative", "pell_nth",
        "pell_general", "pell_general_next", "farey_neighbors", "simplest_between",
        "best_rational", "rational_within"
    };
    private static final String[] INPUT_KINDS = {
        "dd", "i", "i", "di", "di", "ddi", "ddi", "dddi", "d", "d", "d", "d", "d",
        "idd", "didd", "didd", "id", "i", "iiid", "i", "id", "iid", "i", "idd", "idid", "dd", "dd"
    };
    private static final String[] OUTPUT_KINDS = {
        "dd", "", "d", "d", "d", "d", "d", "", "", "d", "", "", "", "d", "", "", "id", "ii", "dd", "ii", "ii", "d", "ii", "idid", "id", "id", "id"
    };
    private static final int[][] BUFFERS = {
        {1}, {1,2}, {}, {0}, {0}, {2,0}, {2}, {3}, {1,2}, {}, {1}, {1}, {1}, {3},
        {3}, {4}, {1}, {}, {3}, {}, {}, {2}, {}, {}, {}, {}, {}
    };
    private static final int[][] C_POSITIONS = {
        {0,1}, {0,2,4}, {0}, {0,2}, {0,2}, {0,2,3}, {0,2,3}, {0,2,3,5},
        {0,2,4,6}, {0,2,4}, {0,2}, {0,2}, {0,2}, {0,2,3,4}, {0,1,2,3},
        {0,1,3,4,5}, {0,1}, {0}, {0,1,2,3}, {0}, {0,1}, {0,1,2}, {0,1,2},
        {0,1,2}, {0,1,2,3}, {0,1}, {0,1}
    };

    private static void require(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }
    private static String camel(String name) {
        StringBuilder out = new StringBuilder();
        boolean upper = false;
        for (char c : name.toCharArray()) {
            if (c == '_') upper = true;
            else { out.append(upper ? Character.toUpperCase(c) : c); upper = false; }
        }
        return out.toString();
    }
    private static String methodName(String name, boolean f32) {
        if (!f32) return camel(name);
        boolean floating = switch (name) {
            case "cf_terms", "best_rational", "rational_within", "pade", "pade_eval",
                 "pslq", "find_poly", "identify_linear", "series_reciprocal", "series_exp", "series_log" -> true;
            default -> false;
        };
        boolean alias = Set.of("convergents", "lll_reduce", "sqrt_cf", "pell").contains(name);
        return camel(name) + (floating || alias ? "" : "F32");
    }
    private static Method method(String name, Object[] args) throws ReflectiveOperationException {
        Class<?>[] types = new Class<?>[args.length];
        for (int j = 0; j < args.length; j++) {
            Object a = args[j];
            types[j] = a instanceof Long ? long.class : a instanceof Double ? double.class
                : a instanceof Float ? float.class : a.getClass();
        }
        return Expmath.class.getMethod(name, types);
    }
    private static Object floating(double value, boolean f32) {
        if (f32) return Float.valueOf((float) value);
        return Double.valueOf(value);
    }
    private static Object floatArray(Number[] a, int start, int end, boolean f32) {
        if (f32) {
            float[] result = new float[end-start];
            for (int i=start; i<end; i++) result[i-start]=a[i].floatValue();
            return result;
        }
        double[] result = new double[end-start];
        for (int i=start; i<end; i++) result[i-start]=a[i].doubleValue();
        return result;
    }
    private static Object zeros(int size, boolean f32) {
        if (f32) return new float[size];
        return new double[size];
    }
    private static long[] integers(Number[] a, int start, int end) {
        long[] result = new long[end-start];
        for (int i=start; i<end; i++) result[i-start]=a[i].longValue();
        return result;
    }
    private static Object[] arguments(int n, Number[] a, boolean f32) {
        int len = a.length;
        return switch(n) {
            case 0 -> new Object[] {floating(a[0].doubleValue(),f32),new long[a[1].intValue()]};
            case 1 -> new Object[] {integers(a,0,len),new long[len],new long[len]};
            case 2 -> new Object[] {integers(a,0,len)};
            case 3,4 -> new Object[] {integers(a,1,len),a[0].longValue()};
            case 5,6 -> new Object[] {integers(a,2,len),a[0].longValue(),new long[a[1].intValue()]};
            case 7 -> new Object[] {integers(a,3,len-a[1].intValue()),a[0].longValue(),
                integers(a,len-a[1].intValue(),len),new long[a[2].intValue()]};
            case 8 -> new Object[] {floatArray(a,3,len,f32),zeros(a[0].intValue(),f32),
                zeros(a[1].intValue(),f32),zeros(a[2].intValue(),f32)};
            case 9 -> new Object[] {floatArray(a,2,2+a[1].intValue(),f32),
                floatArray(a,2+a[1].intValue(),len,f32),floating(a[0].doubleValue(),f32)};
            case 10,11,12 -> new Object[] {floatArray(a,0,len,f32),zeros(len,f32)};
            case 13 -> new Object[] {floatArray(a,2,len,f32),a[0].longValue(),a[1].longValue(),new long[len-2]};
            case 14 -> new Object[] {floating(a[0].doubleValue(),f32),a[1].longValue(),a[2].longValue(),new long[a[3].intValue()]};
            case 15 -> new Object[] {floating(a[0].doubleValue(),f32),floatArray(a,3,len,f32),a[1].longValue(),a[2].longValue(),new long[len-2]};
            case 16 -> new Object[] {a[0].longValue(),new long[a[1].intValue()]};
            case 17,19 -> new Object[] {a[0].longValue()};
            case 18 -> new Object[] {a[0].longValue(),a[1].longValue(),a[2].longValue(),new long[a[3].intValue()]};
            case 20 -> new Object[] {a[0].longValue(),a[1].longValue()};
            case 21 -> new Object[] {a[0].longValue(),a[1].longValue(),new long[2*a[2].intValue()]};
            case 22,23 -> new Object[] {a[0].longValue(),a[1].longValue(),a[2].longValue()};
            case 24 -> new Object[] {a[0].longValue(),a[1].longValue(),a[2].longValue(),a[3].longValue()};
            case 25 -> new Object[] {floating(a[0].doubleValue(),f32),a[1].longValue()};
            case 26 -> new Object[] {floating(a[0].doubleValue(),f32),floating(a[1].doubleValue(),f32)};
            default -> throw new AssertionError(n);
        };
    }
    private static String bits(Object value, char kind) {
        long result;
        if (value instanceof Boolean b) result=Double.doubleToRawLongBits(b ? 1.0 : 0.0);
        else if (kind=='i') result=((Number)value).longValue();
        else result=Double.doubleToRawLongBits(((Number)value).doubleValue());
        return String.format(java.util.Locale.ROOT,"%016x",result);
    }
    private static void flatten(Object result, List<Object> values) throws ReflectiveOperationException {
        if (result == null) return;
        if (result.getClass().isRecord()) {
            for (RecordComponent c : result.getClass().getRecordComponents()) values.add(c.getAccessor().invoke(result));
        } else values.add(result);
    }
    private static void replayRow(String line) throws ReflectiveOperationException {
        String[] columns=line.split("\t",-1);
        int n=Integer.parseInt(columns[2]);
        boolean f32=columns[1].equals("f32");
        String[] input=columns[4].equals("-") ? new String[0] : columns[4].split(",");
        Number[] decoded=new Number[input.length];
        for (int j=0;j<input.length;j++) {
            long value=Long.parseUnsignedLong(input[j],16);
            String kinds=INPUT_KINDS[n];
            if (kinds.charAt(Math.min(j,kinds.length()-1))=='i') decoded[j]=Long.valueOf(value);
            else decoded[j]=Double.valueOf(Double.longBitsToDouble(value));
        }
        Object[] args=arguments(n,decoded,f32);
        int status=Integer.parseInt(columns[6]);
        try {
            Object result=method(methodName(NAMES[n],f32),args).invoke(null,args);
            require(status==0,"expected error "+line);
            List<Object> values=new ArrayList<>();
            flatten(result,values);
            List<String> actual=new ArrayList<>();
            require(values.size()==OUTPUT_KINDS[n].length(),"scalar count "+line);
            for(int j=0;j<values.size();j++) actual.add(bits(values.get(j),OUTPUT_KINDS[n].charAt(j)));
            for(int pos:BUFFERS[n]) {
                Object array=args[pos];
                if(array instanceof long[] v) for(long x:v) actual.add(bits(x,'i'));
                else if(array instanceof double[] v) for(double x:v) actual.add(bits(x,'d'));
                else if(array instanceof float[] v) for(float x:v) actual.add(bits(x,'d'));
            }
            String expected=columns[5].equals("-") ? "" : columns[5];
            require(String.join(",",actual).equals(expected),"bits differ "+columns[3]+"\n"+actual+"\n"+expected);
        } catch(InvocationTargetException failure) {
            if (!(failure.getCause() instanceof ExpmathException e)) throw failure;
            require(status!=0,"unexpected "+e+" for "+line);
            require(Expmath.errorKind(status)==e.kind,"kind "+line);
            int position=status>=256 ? C_POSITIONS[n][(status>>>8)-1] : -1;
            require(e.position==position,"position "+line);
            require((e.field.isEmpty()?"-":e.field).equals(columns[7]),"field "+line);
            require(!e.reason.isEmpty() && e.getMessage().contains(e.kind.name()),"error message");
            require(e.set==0 && e.expected==0 && e.found==0 && e.index==0
                && e.expectedValue==0 && e.foundValue==0,"detail numbers");
        }
    }
    /** Given all header functions, when inspected, then each has a method or explicit reason. */
    static void coverage() throws Exception {
        String header=Files.readString(Path.of("capi/include/ricemath_expmath.h"));
        String readme=Files.readString(Path.of("java/README.md"));
        var matcher=Pattern.compile("^(?:int32_t |const char \\*)(rm_expmath_(\\w+))\\(([^;]*)\\);",Pattern.MULTILINE).matcher(header);
        int count=0;
        while(matcher.find()) {
            String name=matcher.group(2);
            // The forms of this language come with its own task (docs/language-coverage.md).
            if(name.endsWith("_ratio")||name.endsWith("_i64")||name.equals("constant_dd_f32")) continue;
            String base=name.replaceFirst("_f32$","");
            boolean floats=matcher.group(3).contains("float ");
            String javaName=camel(base)+(name.endsWith("_f32")&&!floats?"F32":"");
            List<String> methods=Arrays.stream(Expmath.class.getDeclaredMethods()).map(Method::getName).toList();
            require(methods.contains(javaName)||readme.contains("`"+matcher.group(1)+"`:"),"uncovered "+name);
            require(readme.contains("`"+javaName+"("),"undocumented "+javaName);
            count++;
        }
        require(count>50,"header not parsed");
        System.out.println("Java header coverage passed: "+count+" functions");
    }
    /** Given native fixture results, when replayed, then every bit and error agrees. */
    static void replay() throws Exception {
        List<String> lines=Files.readAllLines(Path.of("target/java-replay.tsv"));
        Set<Integer> covered=new HashSet<>();
        int count=0;
        boolean ended=false;
        for(String line:lines) {
            require(!ended,"row after END");
            if(line.startsWith("END ")) {
                require(count==Integer.parseInt(line.substring(4)),"END count"); ended=true;
            } else if(line.startsWith("R\t")) {
                replayRow(line); covered.add(Integer.valueOf(line.split("\t")[2]));count++;
            } else require(line.startsWith("S\t"),"unknown replay row");
        }
        require(ended && covered.size()==NAMES.length,"incomplete replay");
        System.out.println("Java fixture replay passed: "+count+" rows");
    }
    /** Given rows with variable output sizes, when called directly, then their fixture errors agree. */
    static void supplementary() throws Exception {
        int count=0;
        for(String line:Files.readAllLines(Path.of("target/java-replay.tsv"))) {
            if(!line.startsWith("S\t")) continue;
            String[] skip=line.split("\t");
            if(skip[2].equals("constant")||skip[2].equals("constant_dd")) continue;
            String[] locator=skip[1].split(":");
            String[] row=Files.readAllLines(Path.of("tests",locator[0])).get(Integer.parseInt(locator[1])-1).split("\t");
            String name=row[0];
            boolean f32=locator[0].contains("f32");
            String[] raw=row[2].split(",");
            Object[] args;
            if(name.startsWith("series_")) {
                Number[] coefficients=new Number[raw.length-1];
                for(int j=1;j<raw.length;j++) coefficients[j-1]=Double.valueOf(raw[j]);
                args=new Object[] {floatArray(coefficients,0,coefficients.length,f32),zeros(Integer.parseInt(raw[0]),f32)};
            } else if(name.equals("convergents")) {
                long[] terms=new long[raw.length-2];
                for(int j=2;j<raw.length;j++) terms[j-2]=Long.parseLong(raw[j]);
                args=new Object[] {terms,new long[Integer.parseInt(raw[0])],new long[Integer.parseInt(raw[1])]};
            } else if(name.equals("pslq")) {
                Number[] values=new Number[raw.length-2];
                for(int j=2;j<raw.length;j++) values[j-2]=Double.valueOf(raw[j]);
                args=new Object[] {floatArray(values,0,values.length,f32),Long.valueOf(raw[0]),Long.valueOf(raw[1]),new long[values.length-1]};
            } else if(name.equals("identify_linear")) {
                Number[] basis=new Number[raw.length-4];
                for(int j=4;j<raw.length;j++) basis[j-4]=Double.valueOf(raw[j]);
                args=new Object[] {floating(Double.parseDouble(raw[3]),f32),floatArray(basis,0,basis.length,f32),Long.valueOf(raw[0]),Long.valueOf(raw[1]),new long[basis.length]};
            } else if(name.equals("integer_kernel")) {
                args=new Object[] {new long[0],Long.valueOf(raw[0]),new long[0]};
            } else if(name.equals("solve_integer")) {
                args=new Object[] {new long[0],Long.valueOf(raw[0]),new long[0],new long[0]};
            } else throw new AssertionError("unhandled supplemental row: "+line);
            String error=row[row.length==5?3:4];
            String field=error.substring(error.indexOf(':')+1);
            try {
                method(methodName(name,f32),args).invoke(null,args);
                throw new AssertionError("expected fixture error: "+line);
            } catch(InvocationTargetException failure) {
                require(failure.getCause() instanceof ExpmathException,"unexpected exception "+failure.getCause());
                ExpmathException e=(ExpmathException)failure.getCause();
                require(e.kind==ExpmathException.Kind.INVALID_INPUT && e.field.equals(field),"supplemental error: "+line+" "+e);
            }
            count++;
        }
        require(count>0,"missing supplemental cases");
        System.out.println("Java variable-buffer fixture errors passed: "+count+" rows");
    }

    /** Given constant rows, when called at each precision, then the stored bits agree. */
    static void constants() throws Exception {
        int count=0;
        for (boolean f32 : new boolean[] {false,true}) {
            Path file=Path.of("tests/fixtures/"+(f32?"cases_f32.tsv":"cases.tsv"));
            for(String line:Files.readAllLines(file)) {
                if(!line.startsWith("constant\t")&&!line.startsWith("constant_dd\t")) continue;
                String[] row=line.split("\t");
                int c=Integer.parseInt(row[2]);
                double actual;
                if(row[0].equals("constant_dd")) {
                    var dd=Expmath.constantDd(c);
                    actual=row[3].equals("0")?dd.hi():dd.lo();
                } else if(f32) actual=Expmath.constantF32(c);
                else actual=Expmath.constant(c);
                double expected=Double.parseDouble(row[5]);
                if(f32&&row[0].equals("constant")) expected=(float)expected;
                require(Double.doubleToRawLongBits(actual)==Double.doubleToRawLongBits(expected),"constant "+line);
                count++;
            }
        }
        require(count>=48,"missing constant rows");
        System.out.println("Java constants passed: "+count+" rows");
    }

    private static String child(String classpath, String property, String env, String search, String mode) throws Exception {
        List<String> command=new ArrayList<>();
        command.add(Path.of(System.getProperty("java.home"),"bin","java").toString());
        command.add("--enable-native-access=ALL-UNNAMED");
        command.add("-Djava.library.path="+search);
        if(property!=null) command.add("-Dricemath.expmath.lib="+property);
        command.add("-cp"); command.add(classpath);
        command.add(BindingTest.class.getName());command.add(mode);
        ProcessBuilder builder=new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_EXPMATH_LIB");
        if(env!=null) builder.environment().put("RICEMATH_EXPMATH_LIB",env);
        Process process=builder.start();
        if(!process.waitFor(10,TimeUnit.SECONDS)) {
            process.destroyForcibly(); throw new AssertionError("loader child timed out");
        }
        String output=new String(process.getInputStream().readAllBytes(),java.nio.charset.StandardCharsets.UTF_8);
        require(process.exitValue()==0,"loader child failed: "+output);
        return output;
    }

    /** Given all loader locations, when selected, then the library loads or reports its expected name. */
    static void loader() throws Exception {
        String library=Path.of(System.getProperty("ricemath.expmath.lib")).toAbsolutePath().toString();
        String classes=Path.of("target/java").toAbsolutePath().toString();
        Path dir=Files.createTempDirectory("expmath-java-test-");
        String absent=dir.resolve("absent").toString();
        try {
            require(child(classes,library,absent,absent,"--load").contains("LOADED"),"property precedence");
            require(child(classes,absent,library,absent,"--load").contains("LOADED"),"environment fallback");
            require(child(classes,null,null,Path.of(library).getParent().toString(),"--load").contains("LOADED"),"system path");
            require(child(classes,absent,null,absent,"--missing").contains("MISSING"),"missing message");
            Path jar=dir.resolve("binding.jar");
            try(var output=new java.util.jar.JarOutputStream(Files.newOutputStream(jar));
                var paths=Files.walk(Path.of(classes))) {
                for(Path file:paths.filter(Files::isRegularFile).toList()) {
                    output.putNextEntry(new java.util.jar.JarEntry(Path.of(classes).relativize(file).toString().replace('\\','/')));
                    Files.copy(file,output);output.closeEntry();
                }
                output.putNextEntry(new java.util.jar.JarEntry("native/"+System.mapLibraryName("ricemath_expmath_capi")));
                Files.copy(Path.of(library),output);output.closeEntry();
            }
            require(child(jar.toString(),null,null,absent,"--load").contains("LOADED"),"jar resource");
        } finally {
            try(var paths=Files.walk(dir)) {
                for(Path path:paths.sorted(java.util.Comparator.reverseOrder()).toList()) Files.delete(path);
            }
        }
        System.out.println("Java loader contract passed");
    }

    /** Given the user example, when compiled and run, then its documented output agrees. */
    static void page() throws Exception {
        String readme=Files.readString(Path.of("java/README.md"));
        var source=Pattern.compile("```java\n(.*?)\n```",Pattern.DOTALL).matcher(readme);
        var expected=Pattern.compile("Output:\n\n```text\n(.*?)\n```",Pattern.DOTALL).matcher(readme);
        require(source.find()&&expected.find(),"complete example missing");
        Path dir=Files.createTempDirectory("expmath-java-example-");
        try {
            Path file=dir.resolve("Example.java");Files.writeString(file,source.group(1));
            int status=javax.tools.ToolProvider.getSystemJavaCompiler().run(null,null,null,
                "--release","22","-Xlint:all","-Werror","-cp",System.getProperty("java.class.path"),
                "-d",dir.toString(),file.toString());
            require(status==0,"example did not compile");
            try(var loader=new java.net.URLClassLoader(new java.net.URL[] {dir.toUri().toURL()},BindingTest.class.getClassLoader())) {
                var bytes=new java.io.ByteArrayOutputStream();
                java.io.PrintStream previous=System.out;
                try(var output=new java.io.PrintStream(bytes,true,java.nio.charset.StandardCharsets.UTF_8)) {
                    try {
                        System.setOut(output);
                        loader.loadClass("Example").getMethod("main",String[].class).invoke(null,(Object)new String[0]);
                    } finally {System.setOut(previous);}
                }
                require(bytes.toString(java.nio.charset.StandardCharsets.UTF_8).replace("\r\n","\n").strip().equals(expected.group(1)),"example output differs");
            }
        } finally {
            try(var paths=Files.walk(dir)) {
                for(Path path:paths.sorted(java.util.Comparator.reverseOrder()).toList()) Files.delete(path);
            }
        }
        System.out.println("Java page example passed");
    }

    /** Given invalid inputs, when called, then errors retain details and later calls succeed. */
    static void errors() {
        try { Expmath.bestRational(Double.NaN,113);throw new AssertionError("NaN accepted"); }
        catch(ExpmathException e) {
            require(e.kind==ExpmathException.Kind.INVALID_INPUT && e.field.equals("x")
                && e.position==0 && !e.reason.isEmpty(),"input error detail");
        }
        try { Expmath.pell(4);throw new AssertionError("square accepted"); }
        catch(ExpmathException e) { require(!e.reason.isEmpty(),"square reason"); }
        try { Expmath.bestRational(1,0x1_0000_0000L);throw new AssertionError("u32 wrapped"); }
        catch(IllegalArgumentException expected) { require(expected.getMessage().contains("uint32"),"range reason"); }
        try { Expmath.cfValue(null);throw new AssertionError("null accepted"); }
        catch(NullPointerException expected) { /* A Java null never reaches C. */ }
        require(Expmath.bestRational(Math.PI,113).p()==355,"call after errors");
        long[] empty={};
        require(Expmath.sqrtCf(2,empty).period()==1,"empty non-null buffer");
        // This denominator needs the full uint32 range rather than a signed int.
        require(Expmath.bestRational(0.5,0x8000_0000L).q()==2,"unsigned maxDen");
        System.out.println("Java error contract passed");
    }
    /** Given four threads, when calls overlap, then outputs and details remain isolated. */
    static void threads() throws Exception {
        try(var pool=Executors.newFixedThreadPool(4)) {
            var barrier=new java.util.concurrent.CyclicBarrier(4);
            List<Callable<Void>> calls=new ArrayList<>();
            for(int i=0;i<4;i++) calls.add(()->{
                barrier.await(5,TimeUnit.SECONDS);
                for(int j=0;j<40;j++) {
                    require(Expmath.bestRational(Math.PI,113).p()==355,"thread rational");
                    long[] terms=new long[4];
                    require(Expmath.cfTerms(Math.PI,terms).n()==4 && terms[0]==3,"thread buffer");
                    try { Expmath.rationalWithin(Double.NaN,0.1);throw new AssertionError("thread invalid"); }
                    catch(ExpmathException e) { require(e.field.equals("x"),"thread detail"); }
                }
                return null;
            });
            for(var future:pool.invokeAll(calls,20,TimeUnit.SECONDS)) future.get();
        }
        System.out.println("Java four-thread contract passed");
    }
    /** Run every binding contract.
     * @param args unused
     * @throws Exception on any failed contract
     */
    public static void main(String[] args) throws Exception {
        if(args.length>0) {
            if(args[0].equals("--load")) {require(!Expmath.version().isEmpty(),"version");System.out.println("LOADED");return;}
            if(args[0].equals("--missing")) {
                try {Expmath.version();throw new AssertionError("missing library loaded");}
                catch(UnsatisfiedLinkError e) {
                    require(e.getMessage().contains("ricemath.expmath.lib")&&e.getMessage().contains(System.mapLibraryName("ricemath_expmath_capi")),"missing library message");
                    System.out.println("MISSING");return;
                }
            }
        }
        coverage(); replay(); supplementary(); constants(); errors(); threads();
        if (args.length == 0) loader();
        page();
        require(!Expmath.version().isBlank(),"version");
    }
}
