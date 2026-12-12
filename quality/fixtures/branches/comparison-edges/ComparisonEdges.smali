.class public final LComparisonEdges;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static exclusive(II)I
    .locals 6
    xor-int/2addr p0, p1
    const/16 v0, 0xb
    const/4 v1, 0x5
    const/4 v2, 0x1
    const/4 v3, 0x0
    if-le p0, v2, :cond_2
    if-le p0, v2, :cond_0
    goto :goto_2
    :cond_0
    const/4 v4, 0x7
    :try_start_0
    invoke-static {v4, v3}, LComparisonEdges;->mark(II)I
    move-result v4
    const/4 v5, -0x1
    if-lt v4, v5, :cond_1
    sub-int v4, p0, p0
    xor-int/2addr p1, v4
    goto :goto_0
    :cond_1
    sub-int/2addr p0, p1
    :goto_0
    invoke-static {v2, p0}, LComparisonEdges;->mark(II)I
    move-result p0
    const/4 v2, 0x2
    invoke-static {v2, p1}, LComparisonEdges;->mark(II)I
    move-result v2
    :try_end_0
    .catchall {:try_start_0 .. :try_end_0} :catchall_0
    add-int/2addr p0, v2
    :goto_1
    invoke-static {v1, v3}, LComparisonEdges;->mark(II)I
    move-result v1
    sub-int/2addr p1, v1
    invoke-static {v0, p1}, LComparisonEdges;->mark(II)I
    return p0
    :cond_2
    :goto_2
    const/16 v2, 0xc
    :try_start_1
    invoke-static {v2, p0}, LComparisonEdges;->mark(II)I
    move-result p0
    :try_end_1
    .catchall {:try_start_1 .. :try_end_1} :catchall_0
    goto :goto_1
    :catchall_0
    move-exception p0
    invoke-static {v1, v3}, LComparisonEdges;->mark(II)I
    move-result v1
    sub-int/2addr p1, v1
    invoke-static {v0, p1}, LComparisonEdges;->mark(II)I
    throw p0
.end method

.method public static changed(II)I
    .locals 1
    if-le p0, p1, :cond_0
    const/4 v0, 0x1
    invoke-static {v0, p0}, LComparisonEdges;->mark(II)I
    move-result p0
    if-gt p0, p1, :cond_0
    const/4 p1, 0x2
    invoke-static {p1, p0}, LComparisonEdges;->mark(II)I
    move-result p0
    return p0
    :cond_0
    const/4 p0, 0x3
    invoke-static {p0, p1}, LComparisonEdges;->mark(II)I
    move-result p0
    return p0
.end method

.method public static multiple(II)I
    .locals 1
    if-lt p0, p1, :cond_1
    const/4 v0, 0x1
    invoke-static {v0, p0}, LComparisonEdges;->mark(II)I
    move-result v0
    if-le v0, p1, :cond_0
    goto :goto_0
    :cond_0
    const/4 p0, 0x4
    invoke-static {p0, p1}, LComparisonEdges;->mark(II)I
    move-result p0
    return p0
    :cond_1
    :goto_0
    if-lt p0, p1, :cond_2
    const/4 p1, 0x2
    invoke-static {p1, p0}, LComparisonEdges;->mark(II)I
    move-result p0
    return p0
    :cond_2
    const/4 p0, 0x3
    invoke-static {p0, p1}, LComparisonEdges;->mark(II)I
    move-result p0
    return p0
.end method
