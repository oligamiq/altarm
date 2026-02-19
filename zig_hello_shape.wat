SimpleBlock(label: 0x1010980)
  branches:
    0x1010a08 <= MergedBranchIntoMulti
  immediate:
    MultipleBlock
      handled:
        labels:
          0x10109d4
        break_after: true
        SimpleBlock(label: 0x10109d4)
          immediate:
            MultipleBlock
              handled:
                labels:
                  0x1010a04
                break_after: true
                SimpleBlock(label: 0x1010a04)
                  branches:
                    0x1010a08 <= MergedBranchIntoMulti
              handled:
                labels:
                  0x1010a24
                break_after: true
                SimpleBlock(label: 0x1010a24)
                  branches:
                    0x1010a48 <= MergedBranchIntoMulti
  next:
    MultipleBlock
      handled:
        labels:
          0x1010a08
        break_after: false
        SimpleBlock(label: 0x1010a08)
          branches:
            0x1010a48 <= MergedBranch
      handled:
        labels:
          0x1010a48
        break_after: true
        SimpleBlock(label: 0x1010a48)
          immediate:
            SimpleBlock(label: 0x1011c84)
              branches:
                0x1011ea0 <= MergedBranch
              immediate:
                MultipleBlock
                  handled:
                    labels:
                      0x1011c88
                    break_after: true
                    SimpleBlock(label: 0x1011c88)
                      immediate:
                        LoopBlock(loop_id: 0)
                          inner:
                            SimpleBlock(label: 0x1011ce4)
                              branches:
                                0x1011d0c <= MergedBranch
                              immediate:
                                MultipleBlock
                                  handled:
                                    labels:
                                      0x1011d08
                                    break_after: true
                                    SimpleBlock(label: 0x1011d08)
                                      branches:
                                        0x1011d0c <= MergedBranch
                              next:
                                SimpleBlock(label: 0x1011d0c)
                                  branches:
                                    0x1011d20 <= MergedBranch
                                  immediate:
                                    MultipleBlock
                                      handled:
                                        labels:
                                          0x1011d1c
                                        break_after: true
                                        SimpleBlock(label: 0x1011d1c)
                                          branches:
                                            0x1011d20 <= MergedBranch
                                  next:
                                    SimpleBlock(label: 0x1011d20)
                                      branches:
                                        0x1011d40 <= MergedBranch
                                      immediate:
                                        MultipleBlock
                                          handled:
                                            labels:
                                              0x1011d3c
                                            break_after: true
                                            SimpleBlock(label: 0x1011d3c)
                                              branches:
                                                0x1011d40 <= MergedBranch
                                      next:
                                        SimpleBlock(label: 0x1011d40)
                                          branches:
                                            0x1011d54 <= MergedBranch
                                          immediate:
                                            MultipleBlock
                                              handled:
                                                labels:
                                                  0x1011d50
                                                break_after: true
                                                SimpleBlock(label: 0x1011d50)
                                                  branches:
                                                    0x1011d54 <= MergedBranch
                                          next:
                                            SimpleBlock(label: 0x1011d54)
                                              branches:
                                                0x1011d74 <= MergedBranch
                                              immediate:
                                                MultipleBlock
                                                  handled:
                                                    labels:
                                                      0x1011d70
                                                    break_after: true
                                                    SimpleBlock(label: 0x1011d70)
                                                      branches:
                                                        0x1011d74 <= MergedBranch
                                              next:
                                                SimpleBlock(label: 0x1011d74)
                                                  branches:
                                                    0x1011d88 <= MergedBranch
                                                  immediate:
                                                    MultipleBlock
                                                      handled:
                                                        labels:
                                                          0x1011d84
                                                        break_after: true
                                                        SimpleBlock(label: 0x1011d84)
                                                          branches:
                                                            0x1011d88 <= MergedBranch
                                                  next:
                                                    SimpleBlock(label: 0x1011d88)
                                                      branches:
                                                        0x1011da8 <= MergedBranch
                                                      immediate:
                                                        MultipleBlock
                                                          handled:
                                                            labels:
                                                              0x1011da4
                                                            break_after: true
                                                            SimpleBlock(label: 0x1011da4)
                                                              branches:
                                                                0x1011da8 <= MergedBranch
                                                      next:
                                                        SimpleBlock(label: 0x1011da8)
                                                          branches:
                                                            0x1011dbc <= MergedBranch
                                                          immediate:
                                                            MultipleBlock
                                                              handled:
                                                                labels:
                                                                  0x1011db8
                                                                break_after: true
                                                                SimpleBlock(label: 0x1011db8)
                                                                  branches:
                                                                    0x1011dbc <= MergedBranch
                                                          next:
                                                            SimpleBlock(label: 0x1011dbc)
                                                              branches:
                                                                0x1011ddc <= MergedBranch
                                                              immediate:
                                                                MultipleBlock
                                                                  handled:
                                                                    labels:
                                                                      0x1011dd8
                                                                    break_after: true
                                                                    SimpleBlock(label: 0x1011dd8)
                                                                      branches:
                                                                        0x1011ddc <= MergedBranch
                                                              next:
                                                                SimpleBlock(label: 0x1011ddc)
                                                                  branches:
                                                                    0x1011df0 <= MergedBranch
                                                                  immediate:
                                                                    MultipleBlock
                                                                      handled:
                                                                        labels:
                                                                          0x1011dec
                                                                        break_after: true
                                                                        SimpleBlock(label: 0x1011dec)
                                                                          branches:
                                                                            0x1011df0 <= MergedBranch
                                                                  next:
                                                                    SimpleBlock(label: 0x1011df0)
                                                                      branches:
                                                                        0x1011e10 <= MergedBranch
                                                                      immediate:
                                                                        MultipleBlock
                                                                          handled:
                                                                            labels:
                                                                              0x1011e0c
                                                                            break_after: true
                                                                            SimpleBlock(label: 0x1011e0c)
                                                                              branches:
                                                                                0x1011e10 <= MergedBranch
                                                                      next:
                                                                        SimpleBlock(label: 0x1011e10)
                                                                          branches:
                                                                            0x1011e24 <= MergedBranch
                                                                          immediate:
                                                                            MultipleBlock
                                                                              handled:
                                                                                labels:
                                                                                  0x1011e20
                                                                                break_after: true
                                                                                SimpleBlock(label: 0x1011e20)
                                                                                  branches:
                                                                                    0x1011e24 <= MergedBranch
                                                                          next:
                                                                            SimpleBlock(label: 0x1011e24)
                                                                              branches:
                                                                                0x1011e44 <= MergedBranch
                                                                              immediate:
                                                                                MultipleBlock
                                                                                  handled:
                                                                                    labels:
                                                                                      0x1011e40
                                                                                    break_after: true
                                                                                    SimpleBlock(label: 0x1011e40)
                                                                                      branches:
                                                                                        0x1011e44 <= MergedBranch
                                                                              next:
                                                                                SimpleBlock(label: 0x1011e44)
                                                                                  branches:
                                                                                    0x1011e58 <= MergedBranch
                                                                                  immediate:
                                                                                    MultipleBlock
                                                                                      handled:
                                                                                        labels:
                                                                                          0x1011e54
                                                                                        break_after: true
                                                                                        SimpleBlock(label: 0x1011e54)
                                                                                          branches:
                                                                                            0x1011e58 <= MergedBranch
                                                                                  next:
                                                                                    SimpleBlock(label: 0x1011e58)
                                                                                      branches:
                                                                                        0x1011e78 <= MergedBranch
                                                                                      immediate:
                                                                                        MultipleBlock
                                                                                          handled:
                                                                                            labels:
                                                                                              0x1011e74
                                                                                            break_after: true
                                                                                            SimpleBlock(label: 0x1011e74)
                                                                                              branches:
                                                                                                0x1011e78 <= MergedBranch
                                                                                      next:
                                                                                        SimpleBlock(label: 0x1011e78)
                                                                                          branches:
                                                                                            0x1011e8c <= MergedBranch
                                                                                          immediate:
                                                                                            MultipleBlock
                                                                                              handled:
                                                                                                labels:
                                                                                                  0x1011e88
                                                                                                break_after: true
                                                                                                SimpleBlock(label: 0x1011e88)
                                                                                                  branches:
                                                                                                    0x1011e8c <= MergedBranch
                                                                                          next:
                                                                                            SimpleBlock(label: 0x1011e8c)
                                                                                              branches:
                                                                                                0x1011ea0 <= LoopBreak(0)
                                                                                                0x1011ce4 <= LoopContinue(0)
              next:
                SimpleBlock(label: 0x1011ea0)
