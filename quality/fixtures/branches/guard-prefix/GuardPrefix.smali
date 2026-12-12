.class public final LGuardPrefix;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static evaluate(II)I
    .locals 2
    const/4 v0, 1
    invoke-static {v0, p0}, LGuardPrefix;->mark(II)I
    move-result v0
    if-gt v0, p1, :keep
    add-int/lit8 p1, p1, 3

  :keep
    const/4 v0, 2
    invoke-static {v0, p0}, LGuardPrefix;->mark(II)I
    move-result v0
    const/4 v1, 3
    invoke-static {v1, p1}, LGuardPrefix;->mark(II)I
    move-result v1
    add-int/2addr v0, v1
    return v0
.end method
