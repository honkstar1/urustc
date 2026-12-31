# libs/fusion/test

All original oracles passed for all three compilers. Seconds are child CPU, one clean campaign per compiler. Test execution includes startup and GDB; small timings need repeats.

| Test | Kind | Compile cppgm | GCC | Clang | Test cppgm | GCC | Clang |
|---|---|---:|---:|---:|---:|---:|---:|
| all.test | RUN | 0.453657 | 1.027754 | 1.577670 | 0.001816 | 0.001924 | 0.001989 |
| any.test | RUN | 0.446431 | 1.003710 | 1.538441 | 0.001796 | 0.001683 | 0.001511 |
| clear.test | RUN | 0.333618 | 0.883932 | 1.209723 | 0.001840 | 0.002063 | 0.002137 |
| copy.test | RUN | 0.285160 | 0.661509 | 0.984841 | 0.001741 | 0.002014 | 0.002162 |
| count.test | RUN | 0.315062 | 0.743024 | 1.091970 | 0.002086 | 0.002044 | 0.001982 |
| count_if.test | RUN | 0.297728 | 0.685882 | 1.006727 | 0.001827 | 0.002194 | 0.001930 |
| erase.test | RUN | 0.408526 | 1.203037 | 1.618013 | 0.001806 | 0.002286 | 0.001812 |
| erase_key.test | RUN | 0.407949 | 1.227700 | 1.530952 | 0.001910 | 0.001992 | 0.001826 |
| filter.test | RUN | 0.371453 | 1.012426 | 1.386754 | 0.002066 | 0.002259 | 0.002136 |
| filter_if.test | RUN | 0.419439 | 1.192561 | 1.643566 | 0.001808 | 0.002334 | 0.002150 |
| find.test | RUN | 0.361119 | 0.864362 | 1.243433 | 0.002002 | 0.002246 | 0.002224 |
| find_if.test | RUN | 0.352335 | 0.775827 | 1.170092 | 0.001770 | 0.002077 | 0.002108 |
| fold.test | RUN | 0.377043 | 0.956325 | 1.395276 | 0.002003 | 0.001954 | 0.002012 |
| for_each.test | RUN | 0.344367 | 0.887406 | 1.208738 | 0.002068 | 0.002054 | 0.002234 |
| insert.test | RUN | 0.489236 | 1.515940 | 1.924585 | 0.001920 | 0.002018 | 0.002138 |
| insert_range.test | RUN | 0.484354 | 1.529575 | 1.957843 | 0.001780 | 0.001936 | 0.002110 |
| iter_fold.test | RUN | 0.562756 | 1.454884 | 2.239572 | 0.002045 | 0.002353 | 0.001976 |
| move.test | RUN | 0.287673 | 0.700894 | 0.990973 | 0.001906 | 0.002104 | 0.002158 |
| none.test | RUN | 0.465316 | 1.006656 | 1.611838 | 0.002014 | 0.002158 | 0.001842 |
| pop_back.test | RUN | 0.447174 | 1.327079 | 1.697742 | 0.001768 | 0.002105 | 0.001627 |
| pop_front.test | RUN | 0.378812 | 1.085795 | 1.396262 | 0.001956 | 0.002320 | 0.001652 |
| push_back.test | RUN | 0.493752 | 1.546914 | 1.854481 | 0.001984 | 0.002358 | 0.001980 |
| push_front.test | RUN | 0.429701 | 1.300607 | 1.572691 | 0.002066 | 0.002143 | 0.001737 |
| remove.test | RUN | 0.469103 | 1.457467 | 1.857811 | 0.001883 | 0.001871 | 0.001858 |
| remove_if.test | RUN | 0.430516 | 1.252189 | 1.598591 | 0.001912 | 0.001852 | 0.001623 |
| replace.test | RUN | 0.399925 | 1.170584 | 1.474273 | 0.002164 | 0.002217 | 0.002101 |
| replace_if.test | RUN | 0.402436 | 1.184388 | 1.480947 | 0.001961 | 0.002389 | 0.002132 |
| reverse_fold.test | RUN | 0.624576 | 1.652978 | 2.526217 | 0.002128 | 0.002112 | 0.001813 |
| reverse_iter_fold.test | RUN | 0.666713 | 1.708143 | 2.687512 | 0.002150 | 0.002010 | 0.002058 |
| reverse.test | RUN | 0.392883 | 1.192618 | 1.527373 | 0.001730 | 0.001982 | 0.002088 |
| segmented_for_each.test | RUN | 0.708311 | 2.284815 | 2.990093 | 0.002068 | 0.002076 | 0.001762 |
| segmented_find.test | RUN | 0.440285 | 1.186293 | 1.729281 | 0.001859 | 0.002106 | 0.001744 |
| segmented_find_if.test | RUN | 0.442267 | 1.204204 | 1.794907 | 0.001799 | 0.002063 | 0.001718 |
| segmented_fold.test | RUN | 0.530628 | 1.620527 | 2.216557 | 0.001946 | 0.002288 | 0.002201 |
| transform.test | RUN | 0.418031 | 1.277718 | 1.611933 | 0.001894 | 0.002299 | 0.001852 |
| join.test | RUN | 0.327272 | 0.763274 | 1.144323 | 0.001910 | 0.002048 | 0.001975 |
| zip.test | RUN | 0.550210 | 1.520854 | 2.090855 | 0.001720 | 0.002242 | 0.002022 |
| zip2.test | RUN | 0.528735 | 1.442254 | 2.049598 | 0.001762 | 0.001910 | 0.001934 |
| zip_ignore.test | RUN | 0.408783 | 1.002838 | 1.367297 | 0.001909 | 0.001944 | 0.001721 |
| flatten.test | RUN | 0.377523 | 1.119814 | 1.432071 | 0.001754 | 0.002386 | 0.002022 |
| ticket-5490.test | COMPILE | 0.201370 | 0.491105 | 0.601369 | — | — | — |
| as_deque.test | RUN | 0.381005 | 1.032130 | 1.497056 | 0.001916 | 0.002218 | 0.001869 |
| as_list.test | RUN | 0.426506 | 1.284050 | 1.591392 | 0.001986 | 0.002016 | 0.002064 |
| as_map.test | RUN | 0.419602 | 1.279358 | 1.625228 | 0.001679 | 0.002098 | 0.001938 |
| as_map_assoc.test | RUN | 0.409131 | 1.171347 | 1.509723 | 0.001938 | 0.002236 | 0.002090 |
| as_set.test | RUN | 0.477404 | 1.426880 | 1.804100 | 0.002046 | 0.001882 | 0.002244 |
| as_vector.test | RUN | 0.438664 | 1.285779 | 1.623903 | 0.001674 | 0.002142 | 0.001664 |
| boost_tuple.test | RUN | 0.430966 | 1.300165 | 1.568796 | 0.001812 | 0.002299 | 0.001976 |
| boost_tuple_iterator.test | RUN | 0.297967 | 0.767101 | 1.010700 | 0.001706 | 0.001896 | 0.002014 |
| cons.test | RUN | 0.538245 | 1.432509 | 1.962464 | 0.001890 | 0.002116 | 0.002228 |
| convert_boost_tuple.test | RUN | 0.343889 | 1.079416 | 1.285815 | 0.001919 | 0.002222 | 0.001971 |
| convert_deque.test | RUN | 0.344808 | 1.086007 | 1.270086 | 0.001619 | 0.001877 | 0.001682 |
| convert_list.test | RUN | 0.340728 | 1.092307 | 1.276631 | 0.001645 | 0.002032 | 0.001834 |
| convert_std_pair.test | RUN | 0.358648 | 1.091620 | 1.303234 | 0.001615 | 0.002338 | 0.001964 |
| convert_std_tuple.test | RUN | 0.342138 | 1.068462 | 1.273097 | 0.001938 | 0.002015 | 0.001624 |
| convert_vector.test | RUN | 0.341546 | 1.073776 | 1.241180 | 0.001700 | 0.002072 | 0.001632 |
| filter_view.test | RUN | 0.403867 | 1.133233 | 1.519196 | 0.001981 | 0.002082 | 0.001948 |
| hash.test | RUN | 0.413674 | 1.023889 | 1.483560 | 0.001488 | 0.002216 | 0.001635 |
| io.test | RUN | 0.453022 | 1.446677 | 1.723050 | 0.001832 | 0.002577 | 0.002278 |
| iterator_range.test | RUN | 0.387882 | 1.089928 | 1.458134 | 0.002066 | 0.002060 | 0.001690 |
| joint_view.test | RUN | 0.532921 | 1.838203 | 2.109091 | 0.002067 | 0.001952 | 0.001663 |
| list_comparison.test | RUN | 0.303180 | 0.741275 | 1.058846 | 0.001664 | 0.002261 | 0.001855 |
| list_construction.test | RUN | 0.297005 | 0.749948 | 1.019211 | 0.001874 | 0.001797 | 0.001808 |
| list_copy.test | RUN | 0.459921 | 1.325741 | 1.722655 | 0.001942 | 0.002338 | 0.002108 |
| list_iterator.test | RUN | 0.306791 | 0.783139 | 0.995575 | 0.001958 | 0.002289 | 0.002075 |
| list_hash.test | RUN | 0.407992 | 1.376772 | 1.493177 | 0.001812 | 0.002118 | 0.002081 |
| list_make.test | RUN | 0.326641 | 0.792180 | 1.139474 | 0.002092 | 0.001901 | 0.001947 |
| list_misc.test | RUN | 0.402318 | 0.967482 | 1.308762 | 0.001718 | 0.002171 | 0.002083 |
| list_mutate.test | RUN | 0.281770 | 0.645905 | 0.961707 | 0.001773 | 0.002124 | 0.001868 |
| list_nest.test | RUN | 0.549659 | 1.745464 | 2.411923 | 0.001530 | 0.002061 | 0.002116 |
| list_tie.test | RUN | 0.305305 | 0.734225 | 0.968648 | 0.001881 | 0.002171 | 0.002046 |
| list_value_at.test | RUN | 0.284996 | 0.684439 | 0.991922 | 0.001882 | 0.001831 | 0.002118 |
| deque_comparison.test | RUN | 0.302689 | 0.761773 | 1.061626 | 0.001662 | 0.001726 | 0.001798 |
| deque_construction.test | RUN | 0.298730 | 0.721266 | 1.010353 | 0.001824 | 0.002003 | 0.002036 |
| deque_copy.test | RUN | 0.437889 | 1.228494 | 1.698297 | 0.001996 | 0.001776 | 0.001755 |
| deque_iterator.test | RUN | 0.295096 | 0.773353 | 1.000158 | 0.001834 | 0.001882 | 0.002042 |
| deque_hash.test | RUN | 0.422062 | 1.312592 | 1.548907 | 0.001724 | 0.002174 | 0.001829 |
| deque_is_constructible.test | COMPILE | 0.158144 | 0.339789 | 0.490942 | — | — | — |
| deque_make.test | RUN | 0.306388 | 0.749038 | 1.077205 | 0.001774 | 0.001900 | 0.002008 |
| deque_misc.test | RUN | 0.387925 | 0.956447 | 1.314330 | 0.001704 | 0.002020 | 0.002028 |
| deque_move.test | RUN | 0.313789 | 0.755802 | 1.019243 | 0.002074 | 0.002041 | 0.001952 |
| deque_mutate.test | RUN | 0.275958 | 0.644245 | 0.930550 | 0.001738 | 0.002202 | 0.001713 |
| deque_nest.test | RUN | 0.810570 | 2.841608 | 3.826485 | 0.002156 | 0.001982 | 0.002022 |
| deque_tie.test | RUN | 0.284934 | 0.695192 | 1.010135 | 0.001910 | 0.001881 | 0.002087 |
| deque_value_at.test | RUN | 0.294111 | 0.684252 | 0.964503 | 0.001838 | 0.001980 | 0.002055 |
| front_extended_deque.test | RUN | 0.404055 | 1.027487 | 1.411958 | 0.001920 | 0.001968 | 0.002266 |
| back_extended_deque.test | RUN | 0.399440 | 0.997603 | 1.375872 | 0.001784 | 0.002169 | 0.001956 |
| make_list.test | RUN | 0.325408 | 0.812582 | 1.142273 | 0.002062 | 0.002134 | 0.001892 |
| make_vector.test | RUN | 0.318624 | 0.868129 | 1.039982 | 0.001842 | 0.002028 | 0.001857 |
| map.test | RUN | 0.424987 | 1.193611 | 1.539651 | 0.001830 | 0.002042 | 0.001708 |
| map_comparison.test | RUN | 0.314607 | 0.790503 | 1.021819 | 0.001751 | 0.002085 | 0.002052 |
| map_construction.test | RUN | 0.306242 | 0.751868 | 1.059240 | 0.001879 | 0.002047 | 0.001687 |
| map_copy.test | RUN | 0.367086 | 0.967826 | 1.258035 | 0.001962 | 0.002032 | 0.001910 |
| map_misc.test | RUN | 0.390567 | 0.951778 | 1.294074 | 0.001644 | 0.001982 | 0.001960 |
| map_move.test | RUN | 0.309148 | 0.810024 | 1.037665 | 0.001723 | 0.001832 | 0.001589 |
| map_mutate.test | RUN | 0.279478 | 0.632840 | 0.936582 | 0.001838 | 0.002092 | 0.001681 |
| map_tie.test | RUN | 0.289385 | 0.645704 | 0.901416 | 0.001964 | 0.002162 | 0.002035 |
| nil.test | RUN | 0.194815 | 0.446683 | 0.662922 | 0.001929 | 0.002249 | 0.001914 |
| nview.test | RUN | 0.375909 | 0.952355 | 1.317331 | 0.001998 | 0.002238 | 0.002060 |
| reverse_view.test | RUN | 0.512598 | 1.537386 | 1.953926 | 0.002154 | 0.002362 | 0.002016 |
| segmented_iterator_range.test | RUN | 0.594044 | 1.826166 | 2.390751 | 0.002134 | 0.002049 | 0.002091 |
| set.test | RUN | 0.372418 | 1.042071 | 1.367326 | 0.001883 | 0.002010 | 0.002148 |
| single_view.test | RUN | 0.347322 | 0.952048 | 1.276657 | 0.002044 | 0.002002 | 0.002013 |
| std_pair.test | RUN | 0.447234 | 1.213689 | 1.537148 | 0.002094 | 0.002086 | 0.001932 |
| boost_array.test | RUN | 0.368558 | 0.855896 | 1.209721 | 0.002003 | 0.002286 | 0.001962 |
| array.test | RUN | 0.372010 | 0.874505 | 1.178519 | 0.001862 | 0.002218 | 0.002051 |
| std_array.test | RUN | 0.362904 | 0.885557 | 1.184412 | 0.002202 | 0.002005 | 0.001898 |
| tuple_comparison.test | RUN | 0.324953 | 0.803017 | 1.067322 | 0.001914 | 0.002129 | 0.001950 |
| tuple_construction.test | RUN | 0.340258 | 0.798560 | 1.118090 | 0.002099 | 0.002104 | 0.001926 |
| tuple_conversion.test | RUN | 0.717668 | 2.428636 | 3.515616 | 0.001654 | 0.001936 | 0.001840 |
| tuple_copy.test | RUN | 0.476015 | 1.422630 | 1.889774 | 0.002126 | 0.001862 | 0.001584 |
| tuple_element.test | RUN | 0.329341 | 0.750190 | 1.069468 | 0.002018 | 0.002234 | 0.001673 |
| tuple_make.test | RUN | 0.340056 | 0.861934 | 1.186456 | 0.002094 | 0.002152 | 0.001705 |
| tuple_misc.test | RUN | 0.419045 | 1.032868 | 1.393944 | 0.001987 | 0.002002 | 0.002121 |
| tuple_mutate.test | RUN | 0.297165 | 0.701866 | 1.050009 | 0.001963 | 0.001924 | 0.001812 |
| tuple_nest.test | RUN | 1.143899 | 4.904419 | 6.567554 | 0.002086 | 0.001916 | 0.002125 |
| tuple_hash.test | RUN | 0.423824 | 1.414847 | 1.630137 | 0.002023 | 0.002120 | 0.002080 |
| tuple_tie.test | RUN | 0.315766 | 0.751320 | 1.088342 | 0.001896 | 0.001970 | 0.001768 |
| tuple_traits__maybe_variadic.test | RUN | 0.353246 | 0.926229 | 1.138869 | 0.001819 | 0.001894 | 0.002160 |
| tuple_traits__no_variadic.test | RUN | 0.381443 | 0.936644 | 1.238534 | 0.001938 | 0.002340 | 0.002090 |
| transform_view.test | RUN | 0.508638 | 1.555445 | 1.927430 | 0.001947 | 0.002170 | 0.002256 |
| identity_view.test | RUN | 0.483293 | 1.465333 | 1.879675 | 0.001909 | 0.002003 | 0.002119 |
| vector_comparison.test | RUN | 0.324025 | 0.848657 | 1.051721 | 0.001670 | 0.001884 | 0.002052 |
| vector_construction.test | RUN | 0.307242 | 0.731442 | 1.038335 | 0.001730 | 0.002268 | 0.002056 |
| vector_conversion.test | RUN | 0.816428 | 3.195950 | 4.549361 | 0.002034 | 0.002216 | 0.001904 |
| vector_copy.test | RUN | 0.466000 | 1.407804 | 1.896524 | 0.001758 | 0.002138 | 0.002068 |
| vector_iterator.test | RUN | 0.298176 | 0.787073 | 1.068492 | 0.002158 | 0.002224 | 0.001914 |
| vector_make.test | RUN | 0.323736 | 0.824065 | 1.076128 | 0.001782 | 0.002190 | 0.001956 |
| vector_misc.test | RUN | 0.397795 | 0.963217 | 1.380557 | 0.001877 | 0.001976 | 0.001928 |
| vector_move.test | RUN | 0.313934 | 0.799696 | 1.012905 | 0.001822 | 0.001840 | 0.002103 |
| vector_mutate.test | RUN | 0.282531 | 0.701866 | 0.924510 | 0.001784 | 0.001846 | 0.002043 |
| vector_n.test | RUN | 0.337547 | 0.830071 | 1.185454 | 0.002030 | 0.002096 | 0.002076 |
| vector_nest.test | RUN | 1.176303 | 5.022268 | 6.599645 | 0.002022 | 0.002020 | 0.001938 |
| vector_hash.test | RUN | 0.416885 | 1.367494 | 1.483014 | 0.002040 | 0.002258 | 0.001957 |
| vector_tie.test | RUN | 0.293378 | 0.743224 | 1.007921 | 0.001939 | 0.001977 | 0.002022 |
| vector_traits__maybe_variadic.test | RUN | 0.317065 | 0.863615 | 1.008055 | 0.002106 | 0.002023 | 0.002062 |
| vector_traits__no_variadic.test | RUN | 0.342545 | 0.903355 | 1.187860 | 0.001887 | 0.002062 | 0.001858 |
| vector_value_at.test | RUN | 0.286987 | 0.690569 | 0.919370 | 0.001776 | 0.002043 | 0.001850 |
| zip_view.test | RUN | 0.597457 | 1.608614 | 2.396384 | 0.002014 | 0.001733 | 0.001844 |
| zip_view2.test | RUN | 0.474932 | 1.355831 | 1.822733 | 0.002026 | 0.001987 | 0.001990 |
| zip_view_ignore.test | RUN | 0.447199 | 1.181147 | 1.670215 | 0.001708 | 0.002227 | 0.001849 |
| repetitive_view.test | RUN | 0.761891 | 2.149125 | 3.065993 | 0.001763 | 0.002078 | 0.001880 |
| deduce_sequence.test | RUN | 0.361160 | 0.877919 | 1.309870 | 0.001994 | 0.001884 | 0.001758 |
| adapt_adt_named.test | RUN | 0.428175 | 1.251394 | 1.543916 | 0.001820 | 0.002054 | 0.002074 |
| adapt_adt_named_empty.test | RUN | 0.387712 | 1.016518 | 1.298768 | 0.001872 | 0.001842 | 0.001965 |
| adapt_adt.test | RUN | 0.491997 | 1.612743 | 1.870780 | 0.002054 | 0.001888 | 0.002026 |
| adapt_adt_empty.test | RUN | 0.371612 | 1.035949 | 1.300884 | 0.002191 | 0.002020 | 0.002128 |
| adapt_assoc_adt_named.test | RUN | 0.494162 | 1.307250 | 1.713280 | 0.001973 | 0.002124 | 0.001783 |
| adapt_assoc_adt_named_empty.test | RUN | 0.374277 | 0.991825 | 1.259157 | 0.002026 | 0.002266 | 0.002126 |
| adapt_assoc_adt.test | RUN | 0.489079 | 1.309526 | 1.820289 | 0.001834 | 0.002250 | 0.002194 |
| adapt_assoc_adt_empty.test | RUN | 0.372334 | 0.987971 | 1.254347 | 0.001753 | 0.002040 | 0.002126 |
| adapt_assoc_struct_named.test | RUN | 0.476106 | 1.294121 | 1.672627 | 0.001482 | 0.002085 | 0.001884 |
| adapt_assoc_struct_named_empty.test | RUN | 0.378395 | 0.958898 | 1.291717 | 0.001741 | 0.002140 | 0.001877 |
| adapt_assoc_struct.test | RUN | 0.423663 | 1.227271 | 1.529770 | 0.002036 | 0.002001 | 0.002132 |
| adapt_assoc_struct_empty.test | RUN | 0.366443 | 0.994224 | 1.285271 | 0.001808 | 0.002305 | 0.001966 |
| adapt_assoc_tpl_adt.test | RUN | 0.498083 | 1.390390 | 1.833000 | 0.002008 | 0.002196 | 0.001792 |
| adapt_assoc_tpl_adt_empty.test | RUN | 0.376462 | 0.986529 | 1.260465 | 0.001530 | 0.002234 | 0.002188 |
| adapt_assoc_tpl_struct.test | RUN | 0.417582 | 1.205196 | 1.487840 | 0.001831 | 0.002184 | 0.001586 |
| adapt_assoc_tpl_struct_empty.test | RUN | 0.374606 | 0.993743 | 1.290759 | 0.002084 | 0.002118 | 0.001748 |
| adapt_struct_named.test | RUN | 0.430251 | 1.202146 | 1.499302 | 0.001902 | 0.002338 | 0.001794 |
| adapt_struct_named_empty.test | RUN | 0.382727 | 0.994368 | 1.258479 | 0.002090 | 0.002336 | 0.001998 |
| adapt_struct.test | RUN | 0.464045 | 1.382638 | 1.694346 | 0.001753 | 0.002297 | 0.002130 |
| adapt_struct_empty.test | RUN | 0.372949 | 0.997813 | 1.299899 | 0.001860 | 0.002103 | 0.002018 |
| adapt_tpl_adt.test | RUN | 0.484555 | 1.607999 | 1.744798 | 0.001958 | 0.001908 | 0.001948 |
| adapt_tpl_adt_empty.test | RUN | 0.382933 | 0.991928 | 1.310120 | 0.001693 | 0.002152 | 0.001911 |
| adapt_tpl_struct.test | RUN | 0.396065 | 1.122562 | 1.385622 | 0.002057 | 0.001947 | 0.002053 |
| adapt_tpl_struct_empty.test | RUN | 0.370558 | 1.040786 | 1.269869 | 0.001951 | 0.002102 | 0.002078 |
| adt_attribute_proxy.test | RUN | 0.431627 | 0.981956 | 1.386834 | 0.002000 | 0.002236 | 0.001847 |
| define_struct.test | RUN | 0.518408 | 1.381374 | 1.787366 | 0.002049 | 0.002292 | 0.002024 |
| define_struct_empty.test | RUN | 0.452048 | 1.125129 | 1.472302 | 0.002094 | 0.002312 | 0.002104 |
| define_struct_move.test | RUN | 0.287597 | 0.636714 | 0.895466 | 0.001850 | 0.002296 | 0.002066 |
| define_struct_inline.test | RUN | 0.525128 | 1.643661 | 1.996855 | 0.001752 | 0.002263 | 0.002020 |
| define_struct_inline_empty.test | RUN | 0.459989 | 1.121574 | 1.503103 | 0.001902 | 0.001919 | 0.002068 |
| define_struct_inline_move.test | RUN | 0.299854 | 0.688852 | 0.917705 | 0.001931 | 0.002057 | 0.001997 |
| define_assoc_struct.test | RUN | 0.490815 | 1.304747 | 1.679928 | 0.001997 | 0.002028 | 0.002101 |
| define_assoc_struct_empty.test | RUN | 0.442372 | 1.117208 | 1.450320 | 0.001960 | 0.002170 | 0.002038 |
| define_assoc_struct_move.test | RUN | 0.285751 | 0.630780 | 0.908897 | 0.001970 | 0.002164 | 0.001888 |
| define_tpl_struct.test | RUN | 0.480140 | 1.299492 | 1.695847 | 0.002178 | 0.001988 | 0.001740 |
| define_tpl_struct_empty.test | RUN | 0.455391 | 1.167281 | 1.503232 | 0.001736 | 0.002215 | 0.001930 |
| define_tpl_struct_move.test | RUN | 0.290953 | 0.657410 | 0.908925 | 0.002106 | 0.001856 | 0.001738 |
| define_tpl_struct_inline.test | RUN | 0.527672 | 1.547735 | 1.834787 | 0.002088 | 0.002370 | 0.001968 |
| define_tpl_struct_inline_empty.test | RUN | 0.451195 | 1.178479 | 1.484733 | 0.001900 | 0.002024 | 0.002032 |
| define_tpl_struct_inline_move.test | RUN | 0.278946 | 0.628239 | 0.947091 | 0.001944 | 0.001952 | 0.001964 |
| define_assoc_tpl_struct.test | RUN | 0.490836 | 1.324411 | 1.760507 | 0.002079 | 0.002254 | 0.002130 |
| define_assoc_tpl_struct_empty.test | RUN | 0.449404 | 1.138555 | 1.502928 | 0.001992 | 0.002138 | 0.002160 |
| define_assoc_tpl_struct_move.test | RUN | 0.289116 | 0.665374 | 0.899850 | 0.001866 | 0.001895 | 0.002040 |
| std_tuple.test | RUN | 0.305251 | 0.755765 | 0.993044 | 0.001970 | 0.002340 | 0.001670 |
| std_tuple_iterator.test | RUN | 0.301709 | 0.785202 | 1.012956 | 0.001938 | 0.002092 | 0.001885 |
| ref_vector.test | RUN | 0.334845 | 0.768849 | 1.079417 | 0.002034 | 0.002038 | 0.001884 |
| flatten_view.test | RUN | 0.355671 | 0.978539 | 1.260317 | 0.002120 | 0.002262 | 0.001824 |
| github-159.test | COMPILE | 0.162044 | 0.356440 | 0.466291 | — | — | — |
| github-176.test | RUN | 0.335331 | 0.860589 | 1.097099 | 0.001936 | 0.002346 | 0.001946 |
| size.test | COMPILE | 0.288129 | 0.592544 | 0.822071 | — | — | — |
| fused.test | RUN | 0.394264 | 0.928195 | 1.309845 | 0.001837 | 0.001930 | 0.002062 |
| fused_function_object.test | RUN | 0.299146 | 0.691963 | 0.946889 | 0.001786 | 0.002034 | 0.002064 |
| fused_procedure.test | RUN | 0.377678 | 0.903826 | 1.260575 | 0.001873 | 0.002060 | 0.001882 |
| unfused.test | RUN | 0.307716 | 0.722236 | 1.034382 | 0.002066 | 0.001918 | 0.001957 |
| unfused_typed.test | RUN | 0.308879 | 0.773890 | 1.030254 | 0.001892 | 0.002215 | 0.002116 |
| make_fused.test | RUN | 0.397834 | 0.932735 | 1.353686 | 0.002016 | 0.002070 | 0.001939 |
| make_fused_function_object.test | RUN | 0.304045 | 0.694598 | 0.943064 | 0.001862 | 0.002060 | 0.001802 |
| make_fused_procedure.test | RUN | 0.389381 | 0.891813 | 1.248880 | 0.002150 | 0.002202 | 0.002122 |
| make_unfused.test | RUN | 0.304798 | 0.711493 | 0.997198 | 0.002134 | 0.002102 | 0.002194 |
| invoke.test | RUN | 0.788706 | 2.537404 | 3.312944 | 0.001775 | 0.001880 | 0.001938 |
| invoke_function_object.test | RUN | 0.374275 | 0.891399 | 1.300113 | 0.001998 | 0.001998 | 0.002110 |
| invoke_procedure.test | RUN | 0.637417 | 1.938721 | 2.498777 | 0.001883 | 0.002110 | 0.002002 |
| swap.test | RUN | 0.445879 | 1.138487 | 1.675872 | 0.001760 | 0.002240 | 0.001867 |
| is_sequence.test | COMPILE | 0.078991 | 0.170185 | 0.206254 | — | — | — |
| is_view.test | COMPILE | 0.078046 | 0.170768 | 0.203689 | — | — | — |
| pair_deque.test | COMPILE | 0.168478 | 0.365122 | 0.505720 | — | — | — |
| pair_list.test | COMPILE | 0.165727 | 0.355504 | 0.465858 | — | — | — |
| pair_map.test | COMPILE | 0.172710 | 0.386778 | 0.517036 | — | — | — |
| pair_set.test | COMPILE | 0.181804 | 0.381752 | 0.463709 | — | — | — |
| pair_vector.test | COMPILE | 0.169303 | 0.372188 | 0.480559 | — | — | — |
| pair_nest.test | COMPILE | 0.073515 | 0.155484 | 0.202541 | — | — | — |
| index_sequence.test | COMPILE | 0.060718 | 0.106947 | 0.130415 | — | — | — |
| and.test | COMPILE | 0.045687 | 0.082258 | 0.093260 | — | — | — |
| tag_of.test | COMPILE | 0.078416 | 0.155961 | 0.186125 | — | — | — |
| unused.test | COMPILE | 0.043002 | 0.106241 | 0.108156 | — | — | — |
| tag_of_fallback.test | COMPILE | 0.076925 | 0.161059 | 0.197145 | — | — | — |
| make_pair_r-value.test | COMPILE | 0.049661 | 0.123318 | 0.188666 | — | — | — |
| quick.test | RUN | 0.193791 | 0.472544 | 0.560773 | 0.000676 | 0.001646 | 0.001232 |

## Native runtime replay

Child CPU of successful native tests, with process startup included; GDB and expected-failure executions are correctness-only. Two warmups per compiler, four A/A observations per reference and mirrored ABBA/BAAB blocks. Short tests repeat up to ten times, identically across compilers; CPU is divided by repetitions before summing tests. Executable hashes and output checks stay outside process timers. All runs must pass their original native oracle. Output hashes record equality or variation across the complete campaign; test reports may print times or addresses.

| Reference | CPU speedup ↑ | Paired blocks | A/A speedup |
|---|---:|---|---:|
| gcc | 1.009× | 1.006×, 1.012× | 1.003× |
| clang | 0.995× | 1.002×, 0.989× | 0.996× |

† A/A drift or paired-block spread exceeds 5%; small differences are unresolved. 1375 native tests in the full cohort; 1360 have byte-identical output throughout. [Raw replay evidence in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

| Test | Repeats | CPU cppgm | GCC | Clang | Output check |
|---|---:|---:|---:|---:|---|
| adapt_adt.test | 10 | 0.001234s | 0.001285s | 0.001212s | byte equality observed |
| adapt_adt_empty.test | 10 | 0.001239s | 0.001282s | 0.001183s | byte equality observed |
| adapt_adt_named.test | 10 | 0.001243s | 0.001244s | 0.001244s | byte equality observed |
| adapt_adt_named_empty.test | 10 | 0.001270s | 0.001276s | 0.001268s | byte equality observed |
| adapt_assoc_adt.test | 10 | 0.001249s | 0.001236s | 0.001232s | byte equality observed |
| adapt_assoc_adt_empty.test | 10 | 0.001231s | 0.001228s | 0.001193s | byte equality observed |
| adapt_assoc_adt_named.test | 10 | 0.001227s | 0.001183s | 0.001274s | byte equality observed |
| adapt_assoc_adt_named_empty.test | 10 | 0.001291s | 0.001227s | 0.001233s | byte equality observed |
| adapt_assoc_struct.test | 10 | 0.001264s | 0.001255s | 0.001227s | byte equality observed |
| adapt_assoc_struct_empty.test | 10 | 0.001237s | 0.001273s | 0.001209s | byte equality observed |
| adapt_assoc_struct_named.test | 10 | 0.001218s | 0.001245s | 0.001205s | byte equality observed |
| adapt_assoc_struct_named_empty.test | 10 | 0.001226s | 0.001260s | 0.001200s | byte equality observed |
| adapt_assoc_tpl_adt.test | 10 | 0.001217s | 0.001266s | 0.001259s | byte equality observed |
| adapt_assoc_tpl_adt_empty.test | 10 | 0.001199s | 0.001265s | 0.001257s | byte equality observed |
| adapt_assoc_tpl_struct.test | 10 | 0.001245s | 0.001246s | 0.001297s | byte equality observed |
| adapt_assoc_tpl_struct_empty.test | 10 | 0.001201s | 0.001229s | 0.001238s | byte equality observed |
| adapt_struct.test | 10 | 0.001219s | 0.001196s | 0.001253s | byte equality observed |
| adapt_struct_empty.test | 10 | 0.001234s | 0.001225s | 0.001264s | byte equality observed |
| adapt_struct_named.test | 10 | 0.001228s | 0.001256s | 0.001224s | byte equality observed |
| adapt_struct_named_empty.test | 10 | 0.001263s | 0.001236s | 0.001247s | byte equality observed |
| adapt_tpl_adt.test | 10 | 0.001276s | 0.001242s | 0.001210s | byte equality observed |
| adapt_tpl_adt_empty.test | 10 | 0.001238s | 0.001254s | 0.001264s | byte equality observed |
| adapt_tpl_struct.test | 10 | 0.001266s | 0.001210s | 0.001228s | byte equality observed |
| adapt_tpl_struct_empty.test | 10 | 0.001271s | 0.001216s | 0.001208s | byte equality observed |
| adt_attribute_proxy.test | 10 | 0.001172s | 0.001244s | 0.001185s | byte equality observed |
| all.test | 10 | 0.001209s | 0.001238s | 0.001169s | byte equality observed |
| any.test | 10 | 0.001181s | 0.001172s | 0.001186s | byte equality observed |
| array.test | 10 | 0.001195s | 0.001190s | 0.001184s | byte equality observed |
| as_deque.test | 10 | 0.001175s | 0.001251s | 0.001195s | byte equality observed |
| as_list.test | 10 | 0.001237s | 0.001280s | 0.001266s | byte equality observed |
| as_map.test | 10 | 0.001260s | 0.001273s | 0.001177s | byte equality observed |
| as_map_assoc.test | 10 | 0.001280s | 0.001271s | 0.001204s | byte equality observed |
| as_set.test | 10 | 0.001246s | 0.001304s | 0.001261s | byte equality observed |
| as_vector.test | 9 | 0.001271s | 0.001269s | 0.001216s | byte equality observed |
| back_extended_deque.test | 10 | 0.001279s | 0.001234s | 0.001177s | byte equality observed |
| boost_array.test | 10 | 0.001178s | 0.001191s | 0.001198s | byte equality observed |
| boost_tuple.test | 10 | 0.001222s | 0.001213s | 0.001225s | byte equality observed |
| boost_tuple_iterator.test | 10 | 0.001178s | 0.001214s | 0.001212s | byte equality observed |
| clear.test | 10 | 0.001245s | 0.001211s | 0.001220s | byte equality observed |
| cons.test | 10 | 0.001276s | 0.001250s | 0.001239s | byte equality observed |
| convert_boost_tuple.test | 10 | 0.001222s | 0.001173s | 0.001200s | byte equality observed |
| convert_deque.test | 9 | 0.001172s | 0.001236s | 0.001254s | byte equality observed |
| convert_list.test | 10 | 0.001200s | 0.001191s | 0.001232s | byte equality observed |
| convert_std_pair.test | 10 | 0.001217s | 0.001192s | 0.001214s | byte equality observed |
| convert_std_tuple.test | 10 | 0.001198s | 0.001213s | 0.001199s | byte equality observed |
| convert_vector.test | 10 | 0.001240s | 0.001240s | 0.001225s | byte equality observed |
| copy.test | 10 | 0.001206s | 0.001231s | 0.001202s | byte equality observed |
| count.test | 10 | 0.001196s | 0.001236s | 0.001208s | byte equality observed |
| count_if.test | 10 | 0.001202s | 0.001225s | 0.001206s | byte equality observed |
| deduce_sequence.test | 10 | 0.001190s | 0.001164s | 0.001245s | byte equality observed |
| define_assoc_struct.test | 10 | 0.001251s | 0.001215s | 0.001203s | byte equality observed |
| define_assoc_struct_empty.test | 10 | 0.001268s | 0.001282s | 0.001207s | byte equality observed |
| define_assoc_struct_move.test | 10 | 0.001195s | 0.001210s | 0.001198s | byte equality observed |
| define_assoc_tpl_struct.test | 10 | 0.001201s | 0.001217s | 0.001195s | byte equality observed |
| define_assoc_tpl_struct_empty.test | 10 | 0.001202s | 0.001207s | 0.001208s | byte equality observed |
| define_assoc_tpl_struct_move.test | 7 | 0.001162s | 0.001207s | 0.001189s | byte equality observed |
| define_struct.test | 10 | 0.001196s | 0.001214s | 0.001198s | byte equality observed |
| define_struct_empty.test | 10 | 0.001214s | 0.001200s | 0.001321s | byte equality observed |
| define_struct_inline.test | 10 | 0.001216s | 0.001257s | 0.001183s | byte equality observed |
| define_struct_inline_empty.test | 10 | 0.001210s | 0.001273s | 0.001204s | byte equality observed |
| define_struct_inline_move.test | 10 | 0.001174s | 0.001183s | 0.001201s | byte equality observed |
| define_struct_move.test | 10 | 0.001201s | 0.001201s | 0.001217s | byte equality observed |
| define_tpl_struct.test | 10 | 0.001232s | 0.001225s | 0.001250s | byte equality observed |
| define_tpl_struct_empty.test | 10 | 0.001219s | 0.001223s | 0.001220s | byte equality observed |
| define_tpl_struct_inline.test | 10 | 0.001235s | 0.001240s | 0.001272s | byte equality observed |
| define_tpl_struct_inline_empty.test | 10 | 0.001218s | 0.001204s | 0.001254s | byte equality observed |
| define_tpl_struct_inline_move.test | 10 | 0.001180s | 0.001200s | 0.001226s | byte equality observed |
| define_tpl_struct_move.test | 10 | 0.001218s | 0.001240s | 0.001240s | byte equality observed |
| deque_comparison.test | 10 | 0.001188s | 0.001220s | 0.001243s | byte equality observed |
| deque_construction.test | 10 | 0.001196s | 0.001209s | 0.001184s | byte equality observed |
| deque_copy.test | 10 | 0.001216s | 0.001206s | 0.001196s | byte equality observed |
| deque_hash.test | 10 | 0.001197s | 0.001216s | 0.001218s | byte equality observed |
| deque_iterator.test | 10 | 0.001214s | 0.001223s | 0.001214s | byte equality observed |
| deque_make.test | 10 | 0.001184s | 0.001218s | 0.001194s | byte equality observed |
| deque_misc.test | 10 | 0.001171s | 0.001201s | 0.001295s | byte equality observed |
| deque_move.test | 10 | 0.001208s | 0.001244s | 0.001215s | byte equality observed |
| deque_mutate.test | 10 | 0.001157s | 0.001188s | 0.001210s | byte equality observed |
| deque_nest.test | 10 | 0.001176s | 0.001181s | 0.001186s | byte equality observed |
| deque_tie.test | 10 | 0.001187s | 0.001193s | 0.001257s | byte equality observed |
| deque_value_at.test | 10 | 0.001206s | 0.001225s | 0.001234s | byte equality observed |
| erase.test | 10 | 0.001188s | 0.001286s | 0.001220s | byte equality observed |
| erase_key.test | 10 | 0.001210s | 0.001283s | 0.001275s | byte equality observed |
| filter.test | 10 | 0.001198s | 0.001268s | 0.001228s | byte equality observed |
| filter_if.test | 10 | 0.001208s | 0.001267s | 0.001214s | byte equality observed |
| filter_view.test | 10 | 0.001202s | 0.001271s | 0.001228s | byte equality observed |
| find.test | 10 | 0.001242s | 0.001286s | 0.001244s | byte equality observed |
| find_if.test | 10 | 0.001234s | 0.001229s | 0.001273s | byte equality observed |
| flatten.test | 10 | 0.001238s | 0.001214s | 0.001253s | byte equality observed |
| flatten_view.test | 10 | 0.001184s | 0.001252s | 0.001249s | byte equality observed |
| fold.test | 10 | 0.001233s | 0.001239s | 0.001210s | byte equality observed |
| for_each.test | 10 | 0.001249s | 0.001244s | 0.001279s | byte equality observed |
| front_extended_deque.test | 10 | 0.001210s | 0.001189s | 0.001228s | byte equality observed |
| fused.test | 10 | 0.001199s | 0.001226s | 0.001189s | byte equality observed |
| fused_function_object.test | 10 | 0.001176s | 0.001187s | 0.001208s | byte equality observed |
| fused_procedure.test | 10 | 0.001208s | 0.001171s | 0.001234s | byte equality observed |
| github-176.test | 10 | 0.001182s | 0.001157s | 0.001186s | byte equality observed |
| hash.test | 10 | 0.001215s | 0.001221s | 0.001279s | byte equality observed |
| identity_view.test | 10 | 0.001225s | 0.001239s | 0.001233s | byte equality observed |
| insert.test | 10 | 0.001250s | 0.001224s | 0.001300s | byte equality observed |
| insert_range.test | 10 | 0.001240s | 0.001252s | 0.001254s | byte equality observed |
| invoke.test | 10 | 0.001239s | 0.001196s | 0.001268s | byte equality observed |
| invoke_function_object.test | 10 | 0.001185s | 0.001150s | 0.001216s | byte equality observed |
| invoke_procedure.test | 10 | 0.001196s | 0.001227s | 0.001272s | byte equality observed |
| io.test | 10 | 0.001366s | 0.001351s | 0.001348s | byte equality observed |
| iter_fold.test | 10 | 0.001227s | 0.001270s | 0.001233s | byte equality observed |
| iterator_range.test | 10 | 0.001207s | 0.001235s | 0.001260s | byte equality observed |
| join.test | 10 | 0.001198s | 0.001188s | 0.001168s | byte equality observed |
| joint_view.test | 10 | 0.001240s | 0.001240s | 0.001241s | byte equality observed |
| list_comparison.test | 10 | 0.001213s | 0.001212s | 0.001191s | byte equality observed |
| list_construction.test | 10 | 0.001173s | 0.001174s | 0.001178s | byte equality observed |
| list_copy.test | 10 | 0.001189s | 0.001174s | 0.001181s | byte equality observed |
| list_hash.test | 10 | 0.001203s | 0.001214s | 0.001213s | byte equality observed |
| list_iterator.test | 10 | 0.001176s | 0.001239s | 0.001192s | byte equality observed |
| list_make.test | 10 | 0.001229s | 0.001203s | 0.001208s | byte equality observed |
| list_misc.test | 10 | 0.001230s | 0.001220s | 0.001179s | byte equality observed |
| list_mutate.test | 10 | 0.001227s | 0.001232s | 0.001216s | byte equality observed |
| list_nest.test | 10 | 0.001228s | 0.001224s | 0.001163s | byte equality observed |
| list_tie.test | 8 | 0.001194s | 0.001191s | 0.001172s | byte equality observed |
| list_value_at.test | 10 | 0.001192s | 0.001182s | 0.001180s | byte equality observed |
| make_fused.test | 10 | 0.001220s | 0.001185s | 0.001249s | byte equality observed |
| make_fused_function_object.test | 10 | 0.001244s | 0.001197s | 0.001180s | byte equality observed |
| make_fused_procedure.test | 10 | 0.001187s | 0.001247s | 0.001240s | byte equality observed |
| make_list.test | 10 | 0.001177s | 0.001164s | 0.001160s | byte equality observed |
| make_unfused.test | 10 | 0.001212s | 0.001157s | 0.001192s | byte equality observed |
| make_vector.test | 10 | 0.001210s | 0.001199s | 0.001274s | byte equality observed |
| map.test | 10 | 0.001207s | 0.001201s | 0.001194s | byte equality observed |
| map_comparison.test | 10 | 0.001212s | 0.001210s | 0.001205s | byte equality observed |
| map_construction.test | 10 | 0.001183s | 0.001164s | 0.001229s | byte equality observed |
| map_copy.test | 10 | 0.001207s | 0.001189s | 0.001180s | byte equality observed |
| map_misc.test | 10 | 0.001182s | 0.001225s | 0.001214s | byte equality observed |
| map_move.test | 10 | 0.001219s | 0.001178s | 0.001225s | byte equality observed |
| map_mutate.test | 10 | 0.001194s | 0.001172s | 0.001227s | byte equality observed |
| map_tie.test | 10 | 0.001170s | 0.001169s | 0.001212s | byte equality observed |
| move.test | 10 | 0.001216s | 0.001206s | 0.001208s | byte equality observed |
| nil.test | 10 | 0.001200s | 0.001160s | 0.001192s | byte equality observed |
| none.test | 10 | 0.001201s | 0.001164s | 0.001205s | byte equality observed |
| nview.test | 10 | 0.001263s | 0.001197s | 0.001162s | byte equality observed |
| pop_back.test | 10 | 0.001253s | 0.001233s | 0.001205s | byte equality observed |
| pop_front.test | 10 | 0.001282s | 0.001261s | 0.001195s | byte equality observed |
| push_back.test | 10 | 0.001295s | 0.001256s | 0.001195s | byte equality observed |
| push_front.test | 10 | 0.001245s | 0.001232s | 0.001224s | byte equality observed |
| quick.test | 10 | 0.000569s | 0.001141s | 0.001183s | byte equality observed |
| ref_vector.test | 10 | 0.001202s | 0.001240s | 0.001192s | byte equality observed |
| remove.test | 10 | 0.001237s | 0.001223s | 0.001220s | byte equality observed |
| remove_if.test | 10 | 0.001210s | 0.001236s | 0.001216s | byte equality observed |
| repetitive_view.test | 10 | 0.001197s | 0.001197s | 0.001246s | byte equality observed |
| replace.test | 10 | 0.001237s | 0.001226s | 0.001258s | byte equality observed |
| replace_if.test | 10 | 0.001274s | 0.001219s | 0.001250s | byte equality observed |
| reverse.test | 10 | 0.001280s | 0.001227s | 0.001248s | byte equality observed |
| reverse_fold.test | 10 | 0.001221s | 0.001290s | 0.001218s | byte equality observed |
| reverse_iter_fold.test | 10 | 0.001248s | 0.001223s | 0.001241s | byte equality observed |
| reverse_view.test | 10 | 0.001272s | 0.001224s | 0.001285s | byte equality observed |
| segmented_find.test | 10 | 0.001204s | 0.001237s | 0.001174s | byte equality observed |
| segmented_find_if.test | 10 | 0.001183s | 0.001183s | 0.001185s | byte equality observed |
| segmented_fold.test | 10 | 0.001244s | 0.001239s | 0.001211s | byte equality observed |
| segmented_for_each.test | 10 | 0.001218s | 0.001229s | 0.001230s | byte equality observed |
| segmented_iterator_range.test | 10 | 0.001228s | 0.001251s | 0.001280s | byte equality observed |
| set.test | 10 | 0.001277s | 0.001199s | 0.001250s | byte equality observed |
| single_view.test | 10 | 0.001259s | 0.001205s | 0.001219s | byte equality observed |
| std_array.test | 10 | 0.001205s | 0.001212s | 0.001167s | byte equality observed |
| std_pair.test | 10 | 0.001205s | 0.001221s | 0.001180s | byte equality observed |
| std_tuple.test | 10 | 0.001301s | 0.001218s | 0.001169s | byte equality observed |
| std_tuple_iterator.test | 10 | 0.001221s | 0.001191s | 0.001168s | byte equality observed |
| swap.test | 10 | 0.001210s | 0.001175s | 0.001184s | byte equality observed |
| transform.test | 10 | 0.001235s | 0.001248s | 0.001252s | byte equality observed |
| transform_view.test | 10 | 0.001248s | 0.001224s | 0.001239s | byte equality observed |
| tuple_comparison.test | 10 | 0.001214s | 0.001213s | 0.001234s | byte equality observed |
| tuple_construction.test | 10 | 0.001220s | 0.001215s | 0.001151s | byte equality observed |
| tuple_conversion.test | 10 | 0.001177s | 0.001199s | 0.001183s | byte equality observed |
| tuple_copy.test | 10 | 0.001190s | 0.001210s | 0.001267s | byte equality observed |
| tuple_element.test | 10 | 0.001205s | 0.001202s | 0.001186s | byte equality observed |
| tuple_hash.test | 10 | 0.001202s | 0.001225s | 0.001192s | byte equality observed |
| tuple_make.test | 10 | 0.001214s | 0.001228s | 0.001181s | byte equality observed |
| tuple_misc.test | 10 | 0.001197s | 0.001206s | 0.001190s | byte equality observed |
| tuple_mutate.test | 10 | 0.001196s | 0.001241s | 0.001185s | byte equality observed |
| tuple_nest.test | 10 | 0.001197s | 0.001230s | 0.001174s | byte equality observed |
| tuple_tie.test | 10 | 0.001187s | 0.001225s | 0.001163s | byte equality observed |
| tuple_traits__maybe_variadic.test | 10 | 0.001186s | 0.001191s | 0.001169s | byte equality observed |
| tuple_traits__no_variadic.test | 10 | 0.001195s | 0.001179s | 0.001189s | byte equality observed |
| unfused.test | 10 | 0.001212s | 0.001232s | 0.001270s | byte equality observed |
| unfused_typed.test | 10 | 0.001233s | 0.001174s | 0.001207s | byte equality observed |
| vector_comparison.test | 10 | 0.001207s | 0.001195s | 0.001200s | byte equality observed |
| vector_construction.test | 10 | 0.001221s | 0.001183s | 0.001227s | byte equality observed |
| vector_conversion.test | 10 | 0.001190s | 0.001201s | 0.001166s | byte equality observed |
| vector_copy.test | 10 | 0.001212s | 0.001244s | 0.001247s | byte equality observed |
| vector_hash.test | 10 | 0.001222s | 0.001216s | 0.001204s | byte equality observed |
| vector_iterator.test | 10 | 0.001236s | 0.001261s | 0.001220s | byte equality observed |
| vector_make.test | 10 | 0.001255s | 0.001218s | 0.001174s | byte equality observed |
| vector_misc.test | 10 | 0.001241s | 0.001181s | 0.001162s | byte equality observed |
| vector_move.test | 10 | 0.001227s | 0.001191s | 0.001192s | byte equality observed |
| vector_mutate.test | 10 | 0.001185s | 0.001228s | 0.001203s | byte equality observed |
| vector_n.test | 10 | 0.001226s | 0.001236s | 0.001200s | byte equality observed |
| vector_nest.test | 10 | 0.001184s | 0.001185s | 0.001224s | byte equality observed |
| vector_tie.test | 10 | 0.001213s | 0.001229s | 0.001180s | byte equality observed |
| vector_traits__maybe_variadic.test | 10 | 0.001206s | 0.001193s | 0.001240s | byte equality observed |
| vector_traits__no_variadic.test | 10 | 0.001174s | 0.001228s | 0.001187s | byte equality observed |
| vector_value_at.test | 10 | 0.001217s | 0.001224s | 0.001201s | byte equality observed |
| zip.test | 10 | 0.001201s | 0.001269s | 0.001177s | byte equality observed |
| zip2.test | 10 | 0.001220s | 0.001230s | 0.001171s | byte equality observed |
| zip_ignore.test | 10 | 0.001220s | 0.001229s | 0.001220s | byte equality observed |
| zip_view.test | 10 | 0.001190s | 0.001170s | 0.001201s | byte equality observed |
| zip_view2.test | 10 | 0.001222s | 0.001229s | 0.001212s | byte equality observed |
| zip_view_ignore.test | 10 | 0.001174s | 0.001167s | 0.001158s | byte equality observed |

[Raw outcomes, commands and timing observations in CI artifacts](https://github.com/urustc/urustc/actions/runs/52942221194).

[Comparison records](../results.json) · [Host and toolchains](../metadata.json)
