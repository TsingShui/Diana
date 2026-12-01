.class public final LSwitchEntryAccumulator;
.super Ljava/lang/Object;

.method public static choose(I)I
    .registers 3
    .param p0, "key"    # I

    const/4 v0, 0x4
    .local v0, "result":I
    sparse-switch p0, :switch_data

    const/4 v1, 0x4
    invoke-static {v1}, LSwitchEntryEffects;->mark(I)V
    const/4 v0, -0x1
    goto :return

    :head
    const/4 v1, 0x1
    invoke-static {v1}, LSwitchEntryEffects;->mark(I)V
    add-int/lit8 v0, v0, 0x3
    goto :shared

    :other
    const/4 v1, 0x3
    invoke-static {v1}, LSwitchEntryEffects;->mark(I)V
    const/16 v0, 0x10
    goto :return

    :shared
    const/4 v1, 0x2
    invoke-static {v1}, LSwitchEntryEffects;->mark(I)V
    add-int/lit8 v0, v0, 0x6

    :return
    return v0

    :switch_data
    .sparse-switch
        0xa -> :head
        0xb -> :shared
        0x28 -> :other
    .end sparse-switch
.end method
