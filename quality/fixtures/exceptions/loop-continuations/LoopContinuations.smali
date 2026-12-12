.class public final LLoopContinuations;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static rejoin(II)I
    .locals 4
    const/4 v0, 0x1
    invoke-static {v0, p1}, LLoopContinuations;->mark(II)I
    move-result v0
    const/4 v1, 0x0
    :goto_0
    const/4 v2, 0x3
    if-ge v1, v2, :cond_1
    const/4 v3, 0x7
    :try_start_0
    invoke-static {v3, v2}, LLoopContinuations;->mark(II)I
    move-result v2
    xor-int/2addr p1, v2
    if-ge v0, p1, :cond_0
    const/16 v0, 0xb
    const/4 v2, -0x1
    invoke-static {v0, v2}, LLoopContinuations;->mark(II)I
    move-result v0
    add-int/2addr v0, v2
    const/16 v2, 0xc
    invoke-static {v2, v0}, LLoopContinuations;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    goto :goto_1
    :catch_0
    move-exception v0
    :cond_0
    move v0, p0
    :goto_1
    add-int/2addr v0, p1
    add-int/lit8 v1, v1, 0x1
    goto :goto_0
    :cond_1
    const/4 p0, 0x5
    invoke-static {p0, v0}, LLoopContinuations;->mark(II)I
    move-result p0
    const/4 v0, 0x6
    invoke-static {v0, p1}, LLoopContinuations;->mark(II)I
    move-result p1
    add-int/2addr p0, p1
    return p0
.end method

.method public static previous(II)I
    .locals 5
    const/4 v0, 0x1
    invoke-static {v0, v0}, LLoopContinuations;->mark(II)I
    move-result v0
    const/4 v1, 0x0
    move v2, v0
    move v0, p1
    move p1, v2
    move v2, v1
    :goto_0
    const/4 v3, 0x3
    if-ge v2, v3, :cond_2
    if-lez p0, :cond_0
    const/16 v0, 0x8
    invoke-static {v0, v1}, LLoopContinuations;->mark(II)I
    move-result v0
    sub-int/2addr p0, v0
    move v0, p1
    goto :goto_1
    :cond_0
    add-int v0, p1, p0
    if-le v0, p0, :cond_1
    move v4, v0
    move v0, p1
    move p1, v4
    goto :goto_2
    :cond_1
    :goto_1
    add-int/lit8 v2, v2, 0x1
    move v4, v0
    move v0, p1
    move p1, v4
    goto :goto_0
    :cond_2
    :goto_2
    add-int/2addr v0, p1
    invoke-static {v3, p1}, LLoopContinuations;->mark(II)I
    move-result p0
    sub-int/2addr v0, p0
    return v0
.end method

.method public static integer(II)I
    .locals 4
    const/4 v0, 0x1
    const/4 v1, 0x0
    move v2, v1
    :goto_0
    const/4 v3, 0x3
    if-ge v2, v3, :cond_1
    xor-int/2addr p0, p0
    if-ne p0, p1, :cond_0
    const/16 v3, 0xb
    :try_start_0
    invoke-static {v3, p1}, LLoopContinuations;->mark(II)I
    move-result v3
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    goto :goto_1
    :catch_0
    move-exception v3
    sub-int v3, v0, v0
    :goto_1
    sub-int/2addr v0, v3
    :cond_0
    const/4 v3, 0x6
    invoke-static {v3, v0}, LLoopContinuations;->mark(II)I
    move-result v3
    xor-int/2addr p1, v3
    add-int/lit8 v2, v2, 0x1
    goto :goto_0
    :cond_1
    if-ne p0, v0, :cond_2
    goto :goto_2
    :cond_2
    const/4 p0, 0x2
    invoke-static {p0, p1}, LLoopContinuations;->mark(II)I
    move-result v1
    :goto_2
    invoke-static {v3, p1}, LLoopContinuations;->mark(II)I
    move-result p0
    mul-int/2addr v1, p0
    return v1
.end method
