def fatorial(n: Int) -> Int:
    if n <= 1:
        return 1;
    end;
    return n * fatorial(n - 1);
end;
val r = fatorial(5);
