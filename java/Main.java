public class Main {
    public static void main(String[] args) {
        int[] numbers = new int[5];
        numbers = null;
        System.gc();
    }
}
