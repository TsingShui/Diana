.class public final LHandlerInputs;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static keep(II)I
    .locals 1
    const/16 p0, 0xc
    const/4 v0, 0x0
    :try_start_0
    invoke-static {p0, v0}, LHandlerInputs;->mark(II)I
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    goto :goto_0
    :catch_0
    move-exception p0
    move p1, v0
    :goto_0
    return p1
.end method

.method public static replace(II)I
    .locals 2
    const/4 v0, 0x5
    const/4 v1, -0x1
    :try_start_0
    invoke-static {v0, v1}, LHandlerInputs;->mark(II)I
    move-result v0
    add-int/2addr p0, v0
    const/16 v0, 0x8
    invoke-static {v0, p0}, LHandlerInputs;->mark(II)I
    move-result p0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    add-int/lit8 p0, p0, -0x3
    goto :goto_0
    :catch_0
    move-exception p1
    const/4 p1, 0x1
    :goto_0
    mul-int/lit8 p0, p0, 0x15
    mul-int/lit8 p1, p1, 0x2
    add-int/2addr p0, p1
    return p0
.end method

.method public static predicate(II)I
    .locals 2
    const/4 v0, 0x6
    :try_start_0
    invoke-static {v0, p0}, LHandlerInputs;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_1
    const/4 v1, 0x1
    if-gt v0, v1, :cond_0
    goto :goto_0
    :cond_0
    move v1, p1
    :goto_0
    const/16 v0, 0x9
    :try_start_1
    invoke-static {v0, p1}, LHandlerInputs;->mark(II)I
    move-result v0
    :try_end_1
    .catch Ljava/lang/IllegalArgumentException; {:try_start_1 .. :try_end_1} :catch_0
    sub-int/2addr p0, v0
    goto :goto_1
    :catch_0
    move-exception v0
    goto :goto_1
    :catch_1
    move-exception v0
    move v1, p1
    :goto_1
    xor-int/2addr p0, v1
    sub-int/2addr p0, p1
    return p0
.end method
