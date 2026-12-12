.class public final LWordLifetimesControl;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static entries(II)I
    .locals 4
    xor-int v0, p0, p1
    const/4 v1, 0x3
    const/16 v2, 0x9
    const/4 v3, 0x1
    :try_start_0
    invoke-static {v1, v3}, LWordLifetimesControl;->mark(II)I
    move-result v1
    if-le v1, p0, :cond_0
    const/4 v1, 0x4
    invoke-static {v1, v3}, LWordLifetimesControl;->mark(II)I
    move-result v1
    add-int/2addr p0, v1
    goto :goto_0
    :cond_0
    const/4 v1, 0x5
    invoke-static {v1, p0}, LWordLifetimesControl;->mark(II)I
    move-result v1
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0
    xor-int/2addr v1, p1
    xor-int/2addr p1, v1
    :goto_0
    add-int/2addr p0, p1
    add-int/2addr p0, v0
    invoke-static {v2, p1}, LWordLifetimesControl;->mark(II)I
    return p0
    :catchall_0
    move-exception p0
    invoke-static {v2, p1}, LWordLifetimesControl;->mark(II)I
    throw p0
.end method

.method public static carried(II)I
    .locals 3
    add-int/lit8 v0, p0, 0x2
    const/4 v1, 0x0
    :goto_0
    const/4 v2, 0x3
    if-ge v1, v2, :cond_1
    if-le p0, p1, :cond_0
    const/4 p0, 0x6
    const/4 v2, 0x1
    invoke-static {p0, v2}, LWordLifetimesControl;->mark(II)I
    goto :goto_1
    :cond_0
    const/4 v2, 0x7
    invoke-static {v2, p0}, LWordLifetimesControl;->mark(II)I
    move-result p0
    const/16 v2, 0x8
    invoke-static {v2, p0}, LWordLifetimesControl;->mark(II)I
    :goto_1
    const/16 p0, 0x9
    invoke-static {p0, p1}, LWordLifetimesControl;->mark(II)I
    move-result p0
    add-int/lit8 v1, v1, 0x1
    goto :goto_0
    :cond_1
    invoke-static {v2, v0}, LWordLifetimesControl;->mark(II)I
    move-result p0
    const/4 v0, 0x4
    invoke-static {v0, p1}, LWordLifetimesControl;->mark(II)I
    move-result p1
    add-int/2addr p0, p1
    return p0
.end method

.method public static swap(II)I
    .locals 3
    if-ltz p1, :cond_0
    add-int/lit8 p0, p1, 0x1
    goto :goto_0
    :cond_0
    const/16 v0, 0xa
    const/4 v1, 0x0
    :try_start_0
    invoke-static {v0, v1}, LWordLifetimesControl;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_1
    mul-int/2addr p0, v0
    sub-int p0, p1, p0
    move v2, p1
    move p1, p0
    move p0, v2
    :goto_0
    const/16 v0, 0xe
    const/4 v1, -0x1
    :try_start_1
    invoke-static {v0, v1}, LWordLifetimesControl;->mark(II)I
    move-result v0
    :try_end_1
    .catch Ljava/lang/IllegalArgumentException; {:try_start_1 .. :try_end_1} :catch_0
    add-int/2addr p1, v0
    goto :goto_2
    :catch_0
    move-exception v0
    move v2, p1
    move p1, p0
    move p0, v2
    goto :goto_1
    :catch_1
    move-exception p0
    move p0, p1
    :goto_1
    const/16 v0, 0xf
    invoke-static {v0, p1}, LWordLifetimesControl;->mark(II)I
    move-result p1
    move v2, p1
    move p1, p0
    move p0, v2
    :goto_2
    const/4 v0, 0x7
    invoke-static {v0, p0}, LWordLifetimesControl;->mark(II)I
    move-result p0
    const/16 v0, 0x8
    invoke-static {v0, p1}, LWordLifetimesControl;->mark(II)I
    move-result p1
    add-int/2addr p0, p1
    return p0
.end method

.method public static words(II)I
    .locals 4
    const/4 p1, 0x0
    move v1, p0
    move v0, p1
    :goto_0
    const/4 v2, 0x3
    if-ge v0, v2, :cond_1
    if-lt p0, v1, :cond_0
    const/4 v3, -0x1
    invoke-static {v2, v3}, LWordLifetimesControl;->mark(II)I
    goto :goto_1
    :cond_0
    move v1, v2
    :goto_1
    xor-int/2addr v1, p1
    add-int/lit8 v0, v0, 0x1
    goto :goto_0
    :cond_1
    const/4 v0, 0x1
    if-le p0, v0, :cond_2
    goto :goto_2
    :cond_2
    move p0, v0
    :goto_2
    xor-int/2addr p0, p1
    return p0
.end method

.method public static implied(II)I
    .locals 4
    const/4 v0, 0x3
    const/4 v1, 0x0
    move v2, v0
    :goto_0
    if-ge v1, v0, :cond_3
    if-gt v2, p0, :cond_0
    const/4 v3, 0x4
    invoke-static {v3, v2}, LWordLifetimesControl;->mark(II)I
    goto :goto_2
    :cond_0
    if-eq p0, v0, :cond_2
    if-ge p0, v2, :cond_1
    const/4 v2, 0x1
    goto :goto_1
    :cond_1
    const/4 v2, 0x6
    invoke-static {v2, p1}, LWordLifetimesControl;->mark(II)I
    move-result v2
    goto :goto_1
    :cond_2
    move v2, p0
    :goto_1
    add-int/2addr p0, v2
    :goto_2
    add-int/lit8 v1, v1, 0x1
    const/4 v2, -0x1
    goto :goto_0
    :cond_3
    const/4 p1, 0x2
    invoke-static {p1, v2}, LWordLifetimesControl;->mark(II)I
    move-result p1
    invoke-static {v0, p0}, LWordLifetimesControl;->mark(II)I
    move-result p0
    add-int/2addr p1, p0
    return p1
.end method

.method public static shortCircuit(II)I
    .locals 5
    xor-int v0, p0, p1
    const/4 v1, -0x1
    if-gtz p0, :cond_1
    if-lt p1, v1, :cond_1
    const/4 v2, 0x7
    invoke-static {v2, p0}, LWordLifetimesControl;->mark(II)I
    move-result v2
    const/4 v3, 0x3
    invoke-static {v3, v3}, LWordLifetimesControl;->mark(II)I
    move-result v4
    xor-int/2addr v3, v4
    add-int/2addr v3, p1
    const/16 v4, 0xf
    if-eq v3, v4, :cond_0
    move v3, p0
    goto :goto_0
    :cond_0
    move v3, v0
    :goto_0
    add-int/2addr v2, v3
    sub-int/2addr v0, v2
    :cond_1
    const/4 v2, 0x1
    invoke-static {v2, p1}, LWordLifetimesControl;->mark(II)I
    move-result v2
    if-ge v2, v0, :cond_2
    const/4 v0, 0x2
    invoke-static {v0, p0}, LWordLifetimesControl;->mark(II)I
    move-result v1
    :cond_2
    if-gez v1, :cond_3
    goto :goto_1
    :cond_3
    const/16 p0, 0xb
    invoke-static {p0, p1}, LWordLifetimesControl;->mark(II)I
    move-result p0
    const/16 p1, 0xc
    invoke-static {p1, p0}, LWordLifetimesControl;->mark(II)I
    :goto_1
    const/4 p0, 0x0
    return p0
.end method

.method public static caughtTest(II)I
    .locals 3
    add-int/lit8 v0, p0, 0x2
    const/4 v1, 0x7
    const/4 v2, -0x1
    :try_start_0
    invoke-static {v1, v2}, LWordLifetimesControl;->mark(II)I
    move-result v1
    neg-int v1, v1
    const/16 v2, 0x8
    invoke-static {v2, p0}, LWordLifetimesControl;->mark(II)I
    move-result v2
    add-int/2addr v1, v2
    add-int/2addr p0, v1
    if-ne p0, v0, :cond_0
    const/16 p0, 0x9
    const/4 v0, 0x3
    invoke-static {p0, v0}, LWordLifetimesControl;->mark(II)I
    goto :goto_0
    :cond_0
    const/16 p0, 0xa
    const/4 v0, 0x0
    invoke-static {p0, v0}, LWordLifetimesControl;->mark(II)I
    :goto_0
    const/16 p0, 0xb
    invoke-static {p0, p1}, LWordLifetimesControl;->mark(II)I
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    const/4 p0, 0x4
    const/4 p1, 0x1
    :goto_1
    invoke-static {p0, p1}, LWordLifetimesControl;->mark(II)I
    move-result p0
    return p0
    :catch_0
    move-exception p0
    const/16 p0, 0xc
    goto :goto_1
.end method

.method public static oneTest(II)I
    .locals 3
    add-int/lit8 v0, p0, 0x2
    const/4 v1, 0x7
    const/4 v2, -0x1
    invoke-static {v1, v2}, LWordLifetimesControl;->mark(II)I
    move-result v1
    neg-int v1, v1
    const/16 v2, 0x8
    invoke-static {v2, p0}, LWordLifetimesControl;->mark(II)I
    move-result v2
    add-int/2addr v1, v2
    add-int/2addr p0, v1
    if-ne p0, v0, :cond_0
    const/16 p0, 0x9
    const/4 v0, 0x3
    goto :goto_0
    :cond_0
    const/16 p0, 0xa
    const/4 v0, 0x0
    :goto_0
    invoke-static {p0, v0}, LWordLifetimesControl;->mark(II)I
    const/16 p0, 0xb
    invoke-static {p0, p1}, LWordLifetimesControl;->mark(II)I
    move-result p0
    sub-int/2addr p1, p0
    const/16 p0, 0xc
    invoke-static {p0, p1}, LWordLifetimesControl;->mark(II)I
    move-result p0
    const/4 p1, 0x4
    invoke-static {p1, p0}, LWordLifetimesControl;->mark(II)I
    move-result p0
    return p0
.end method
